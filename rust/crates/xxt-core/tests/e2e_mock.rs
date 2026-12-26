//! A whole run against a local mock of 超星 (127.0.0.1): cookies login, course list, chapter
//! list, task cards (the video / audio points are skipped, never played or reported), completion
//! report. Every https://*.chaoxing.com request goes to the mock (`http::test_origin`).

mod common;

use parking_lot::Mutex;
use std::sync::Arc;
use xxt_core::event::{self, Event, Sink};

struct Collect(Mutex<Vec<Event>>);
impl Sink for Collect {
    fn emit(&self, e: &Event) {
        self.0.lock().push(e.clone());
    }
}

#[test]
fn whole_run_against_mock() {
    std::env::set_var("XXTPLUS_TELEMETRY_URL", "off");
    std::env::set_var("XXTPLUS_HOTFIX", "off");
    let (mock, port) = common::mock::start();
    xxt_core::http::test_origin::set(Some(&format!("http://127.0.0.1:{port}")));

    let dir = tempfile::tempdir().unwrap();
    xxt_core::paths::set_data_dir(dir.path());
    std::fs::write(dir.path().join("cookies.txt"), "_uid=42;fid=1024;UID=42").unwrap();
    let config = dir.path().join("config.ini");
    std::fs::write(
        &config,
        "[common]\nuse_cookies = true\ncourse_list = 100\njobs = 2\nauto_homework = false\nwatch_activities = false\ntelemetry = false\n",
    )
    .unwrap();

    let sink = Arc::new(Collect(Mutex::new(Vec::new())));
    event::install(sink.clone(), None, false);
    let code = xxt_core::run::run(&config);

    let logs: Vec<String> = sink
        .0
        .lock()
        .iter()
        .filter_map(|e| match e {
            Event::Log { message, .. } => Some(message.clone()),
            _ => None,
        })
        .collect();
    let all = logs.join("\n");
    assert_eq!(code, 0, "exit code; log:\n{all}");
    assert!(all.contains("本分支不看视频"), "{all}");
    assert!(all.contains("跳过视频：章节 1.1 视频 的 1 个视频 / 音频任务点不播放"), "{all}");
    assert!(!all.contains("任务完成: 第一课.mp4"), "{all}");
    // video not watched: the only finished chapter is 1.2 (already done in the mock)
    assert!(all.contains("完成情况：测试课程 1/2 章（共 50%）"), "{all}");
    assert!(all.contains("所有课程学习任务已完成"), "{all}");
    assert!(!all.contains("张三"), "the name is masked in logs");

    assert!(mock.reports.lock().is_empty(), "no video progress is reported");
    let hits = mock.hits.lock();
    assert!(
        !hits.iter().any(|h| h.contains("fanyalogin")),
        "cookies login did not post the password form"
    );
}
