//! Media scenarios against the mock: one video at a time unless parallel_media, the other
//! task points of a chapter first, pause time not counted as watching, documents, and task points
//! the program cannot do.

mod common;

use common::mock::{self, Mock, Req, HTML, JSON};
use common::scene::{self, SERIAL};
use serde_json::json;

/// Chapters 11 (第一课 + a document) and 13 (第三课), each video 6 s.
fn two_chapters(m: &Mock, r: &Req) -> Option<(u16, &'static str, String)> {
    let _ = m;
    if r.path.ends_with("/studentcourse") {
        return Some((
            200,
            HTML,
            mock::chapter_list(&[("11", "1.1 视频", "todo"), ("13", "1.3 视频", "todo")]),
        ));
    }
    match scene::cards_of(r) {
        Some(("11", "0")) => {
            let doc = json!({"type": "document", "jobid": "d1", "jtoken": "t", "job": true, "otherInfo": "nodeId_11-cpi_300",
                             "property": {"name": "讲义.pdf", "objectid": "od"}});
            return Some((
                200,
                HTML,
                mock::card_page("11", json!([mock::video_card("j1", "o1", "第一课.mp4", false, 0), doc])),
            ));
        }
        Some(("13", "0")) => {
            return Some((
                200,
                HTML,
                mock::card_page("13", json!([mock::video_card("j3", "o3", "第三课.mp4", false, 0)])),
            ))
        }
        Some(_) => return Some((200, HTML, "<html>空</html>".into())),
        None => {}
    }
    if r.path.ends_with("/ananas/job/document") {
        return Some((200, JSON, json!({"status": true, "msg": "ok"}).to_string()));
    }
    scene::video_status(r, 6)
}

fn overlapped(out: &scene::Outcome) -> bool {
    let (s1, e1) = (out.at("开始任务: 第一课.mp4"), out.at("任务完成: 第一课.mp4"));
    let (s3, e3) = (out.at("开始任务: 第三课.mp4"), out.at("任务完成: 第三课.mp4"));
    s1 < e3 && s3 < e1
}

/// Two chapters at once (jobs 2): the videos take turns; the document of chapter 11 is done
/// before its video starts.
#[test]
fn one_video_at_a_time_and_other_tasks_first() {
    let _g = SERIAL.lock();
    let (m, out) = scene::run(json!({"video.confirm_checks": [0.0]}), "jobs = 2", "", two_chapters);
    let log = out.log_text();
    assert_eq!(out.code, 0, "{log}");
    assert!(out.has("视频一次只看一个"), "{log}");
    assert!(!overlapped(&out), "{log}");
    let doc = m.to("/ananas/job/document");
    assert!(!doc.is_empty(), "{log}"); // again in the catch-up pass: the mock never shows the chapter done
    assert_eq!(doc[0].q("jobid"), "d1");
    let first_video = m.to("/ananas/status/o1")[0].at;
    assert!(doc[0].at < first_video, "the document first");
}

/// parallel_media on: both videos play at the same time.
#[test]
fn parallel_media_plays_both() {
    let _g = SERIAL.lock();
    let (_m, out) = scene::run(
        json!({"video.confirm_checks": [0.0]}),
        "jobs = 2\nparallel_media = true",
        "",
        two_chapters,
    );
    let log = out.log_text();
    assert_eq!(out.code, 0, "{log}");
    assert!(overlapped(&out), "{log}");
}

/// Paused right after the first report and resumed 3 s after the task really stopped (not 3 s of
/// wall clock: on a loaded machine the task may reach its next pause check later): the video still
/// reports 6 s of watching, and the end comes at least 6 + 3 s after the start (the pause is not
/// counted, progress does not jump).
#[test]
fn pause_is_not_watching_time() {
    let _g = SERIAL.lock();
    let flag_dir = tempfile::tempdir().unwrap();
    let flag = flag_dir.path().join("pause.flag");
    xxt_core::pause::set_flag_path(Some(flag.clone()));
    let f2 = flag.clone();
    let (m, out) = scene::run(json!({"video.confirm_checks": [0.0]}), "", "", move |_, r| {
        if r.path.contains("/multimedia/log/") && r.q("isdrag") == "3" && !f2.exists() {
            std::fs::write(&f2, "").unwrap();
            let f3 = f2.clone();
            std::thread::spawn(move || {
                scene::wait_for_log("任务已暂停", 120);
                std::thread::sleep(std::time::Duration::from_secs(3));
                let _ = std::fs::remove_file(f3);
            });
        }
        scene::video_status(r, 6)
    });
    xxt_core::pause::set_flag_path(None);
    let log = out.log_text();
    assert_eq!(out.code, 0, "{log}");
    assert!(out.has("任务已暂停，点击“继续”后接着运行"), "{log}");
    let reports = m.to("/multimedia/log/");
    let first = reports.first().unwrap();
    let end = reports.iter().find(|r| r.q("isdrag") == "4").unwrap();
    assert_eq!(end.q("playingTime"), "6");
    assert!(
        end.at.duration_since(first.at).as_secs_f64() >= 8.5,
        "{:?}",
        end.at.duration_since(first.at)
    );
    for r in &reports {
        let t: i64 = r.q("playingTime").parse().unwrap();
        assert!(t <= 6, "never beyond the length: {t}");
    }
}

/// A questionnaire and a discussion: not done by the program; reported as "checking", then still
/// listed after the chapter is read again, so they become reminders listed at the end.
#[test]
fn tasks_the_program_cannot_do_become_reminders() {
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
    let manual = out.manual();
    for name in ["课后问卷", "讨论一下"] {
        let mine: Vec<_> = manual.iter().filter(|(n, ..)| n == name).collect();
        assert!(mine.first().is_some_and(|m| m.2), "checking first: {manual:?}");
        assert!(mine.iter().any(|m| !m.1 && !m.2), "then a reminder: {manual:?}");
    }
    assert!(out.has("自动任务已处理完；"), "{log}");
}

/// 关闭“视频 / 音频”（`common.auto_video = false`）：章节里的视频任务点直接跳过，不播放、不上报、
/// 不算失败、不提醒手动完成；同一章的章节检测照常作答提交。
#[test]
fn video_not_watched_when_auto_video_is_off() {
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
    let (m, out) = scene::run(json!({}), "auto_video = false", TIKU, move |m, r| {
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
    assert!(out.has("已关闭自动看视频"), "{log}");
    assert!(out.has("跳过章节 1.1 视频与检测 的 1 个视频 / 音频任务点"), "{log}");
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
