//! Chapter scenarios against the mock: only 章节检测 (workid) task points are done; video / audio /
//! documents / live and other task points are skipped silently (no reminder). `chapter_filter`
//! limits which chapters are worked on.

mod common;

use common::mock::{self, HTML, JSON};
use common::scene::{self, SERIAL};
use serde_json::json;

/// A questionnaire and a discussion (not `workid`): skipped silently — not done, no reminder.
#[test]
fn other_task_points_are_skipped_silently() {
    let _g = SERIAL.lock();
    let (_m, out) = scene::run(json!({"manual.relogin_every": 0}), "", "", |_, r| {
        if scene::cards_of(r) == Some(("11", "0")) {
            let cards = json!([
                {"type": "questionnaire", "jobid": "q1", "job": true, "property": {"title": "课后问卷"}},
                {"type": "bbs", "jobid": "b1", "job": true, "property": {"title": "讨论一下"}}
            ]);
            return Some((200, HTML, mock::card_page("11", cards)));
        }
        None
    });
    let log = out.log_text();
    assert_eq!(out.code, 0, "{log}");
    assert!(out.has("只做章节检测：章节 1.1 视频 跳过 2 个其他任务点"), "{log}");
    assert!(!log.contains("课后问卷") && !log.contains("讨论一下"), "{log}");
    assert!(out.manual().is_empty(), "{:?}", out.manual());
}

/// 视频 / 音频永远不看：章节里的视频任务点直接跳过，不播放、不上报、不算失败、不提醒手动完成；
/// 同一章的章节检测照常作答提交。
#[test]
fn video_and_audio_are_always_skipped_quizzes_still_done() {
    let _g = SERIAL.lock();
    const TIKU: &str = "[tiku]\nprovider = TikuAdapter\nurl = {origin}/adapter\nsubmit = true\ncover_rate = 0.75\ndelay = 0\n";
    const PAGE: &str = r#"<html><body><form id="form1">
<input type="hidden" name="workId" value="555"/><input type="hidden" name="pyFlag" value=""/>
<input type="hidden" name="courseId" value="100"/><input type="hidden" name="answerwqbid" value="1,2,"/>
<div class="singleQuesId" data="1"><div class="TiMu" data="0"><div class="Zy_TItle">一加一等于几</div>
<ul><li aria-label="A 2">A 2</li><li aria-label="B 3">B 3</li></ul></div></div>
<div class="singleQuesId" data="2"><div class="TiMu" data="3"><div class="Zy_TItle">地球是圆的</div>
<ul><li aria-label="对">对</li><li aria-label="错">错</li></ul></div></div>
</form></body></html>"#;
    let graded = |id: &str| {
        format!(
            r#"<div class="TiMu newTiMu singleQuesId" data="{id}"><div class="Zy_TItle"><span class="newZy_TItle">【单选题】</span>题</div><div class="newAnswerBx"><div class="myAnswerBx"><span class="answerFont">我的答案：</span><div class="fl answerCon">A</div><div class="CorrectOrNot"><span class="marking_dui"></span></div></div></div></div>"#
        )
    };
    let (m, out) = scene::run(json!({}), "", TIKU, move |m, r| {
        if r.path.ends_with("/studentcourse") {
            return Some((200, HTML, mock::chapter_list(&[("11", "1.1 视频与检测", "todo")])));
        }
        if let Some(("11", "0")) = scene::cards_of(r) {
            let video = mock::video_card("j1", "o1", "第一课.mp4", false, 0);
            let work = json!({"type": "workid", "jobid": "work-555", "enc": "e", "job": true,
                              "property": {"title": "第一章检测", "workid": "555"}});
            return Some((200, HTML, mock::card_page("11", json!([video, work]))));
        }
        if r.path.ends_with("/mooc-ans/api/work") {
            let done = !m.to("/work/addStudentWorkNew").is_empty();
            return Some((
                200,
                HTML,
                if done {
                    format!("{}{}", graded("1"), graded("2"))
                } else {
                    PAGE.to_string()
                },
            ));
        }
        if r.path.ends_with("/work/addStudentWorkNew") {
            return Some((200, JSON, json!({"status": true, "msg": "提交成功"}).to_string()));
        }
        let submitted = !m.to("/work/addStudentWorkNew").is_empty();
        if submitted && r.path.ends_with("/work/record-list") {
            return Some((
                200,
                HTML,
                r#"<span class="viewNum">第1次</span><span class="viewScore">100分</span>"#.into(),
            ));
        }
        if submitted && r.path.ends_with("/work/record-detail") {
            return Some((200, HTML, format!("{}{}", graded("1"), graded("2"))));
        }
        if r.path == "/adapter" {
            let q: serde_json::Value = serde_json::from_str(&r.body).unwrap_or_default();
            let title = q["question"].as_str().unwrap_or("");
            let best = if title.contains("一加一") {
                json!(["2"])
            } else if title.contains("地球") {
                json!(["对"])
            } else {
                json!([])
            };
            return Some((200, JSON, json!({"answer": {"bestAnswer": best}}).to_string()));
        }
        None
    });
    let log = out.log_text();
    assert_eq!(out.code, 0, "{log}");
    assert!(out.has("本分支只做章节检测"), "{log}");
    assert!(out.has("只做章节检测：章节 1.1 视频与检测 跳过 1 个其他任务点"), "{log}");
    assert!(m.to("/ananas/status/o1").is_empty(), "video never started:\n{log}");
    assert!(m.to("/multimedia/log/").is_empty(), "{log}");
    assert!(
        !out.manual().iter().any(|(n, ..)| n == "第一课.mp4"),
        "no reminder for a skipped video: {:?}",
        out.manual()
    );
    assert_eq!(m.to("/work/addStudentWorkNew").len(), 1, "{log}");
    assert!(out.has("章节检测全部正确（成绩 100 分），通过！"), "{log}");
}

/// `common.chapter_filter`：只处理匹配的章节（其余章节连任务卡片都不读），并只做其中 `workid`。
#[test]
fn chapter_filter_limits_the_chapters_worked_on() {
    let _g = SERIAL.lock();
    let (m, out) = scene::run(json!({}), "chapter_filter = 测试课程:复数", "", |_, r| {
        if r.path.ends_with("/studentcourse") {
            return Some((
                200,
                HTML,
                mock::chapter_list(&[("11", "1.1 复数", "todo"), ("13", "2.2 其他章节", "todo")]),
            ));
        }
        None
    });
    let log = out.log_text();
    assert_eq!(out.code, 0, "{log}");
    assert!(out.has("只处理这些章节（课程:章节关键字）：测试课程:复数"), "{log}");
    let cards = m.to("/knowledge/cards");
    assert!(!cards.is_empty(), "{log}");
    assert!(cards.iter().all(|r| r.q("knowledgeid") == "11"), "13 must never be opened: {log}");
    assert!(out.manual().is_empty(), "{:?}", out.manual());
}
