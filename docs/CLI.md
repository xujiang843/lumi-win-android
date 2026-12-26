# 命令行用法

不想开窗口（或想在脚本里批量运行）时可以直接用命令行。命令行和窗口版用同一个数据文件夹（`%APPDATA%\Lumi`）、同一份 `config.ini` 和同样的任务逻辑：在窗口里改的设置，命令行里也生效，反过来也一样。

## 命令

```sh
Lumi.exe --cli init                    # 填写账号和密码
Lumi.exe --cli show                    # 查看全部设置（密码、Key 显示为 ******）
Lumi.exe --cli set <分区.名称> <值>     # 改一项设置
Lumi.exe --cli courses                 # 列出课程和课程 ID
Lumi.exe --cli run                     # 开始运行；要回答的问题在终端里问
Lumi.exe --cli run --yes               # 开始运行；所有问题用默认回答，适合无人值守
Lumi.exe --cli help
```

`--data <文件夹>` 写在命令前面可以换一个数据文件夹，例如同一台电脑上用两个账号：

```sh
Lumi.exe --cli --data D:\lumi-b init
Lumi.exe --cli --data D:\lumi-b run --yes
```

退出码：`0` 完成，`1` 出错，`2` 停止（例如登录失败），`3` 没有填写账号。

`run --yes` 的默认回答：没有设置 `common.course_list` 时学习全部课程；AI 连接检查失败时继续运行。按 `Ctrl+C` 停止。

## 常用设置

| 设置项 | 说明 |
| --- | --- |
| `common.course_list` | 只学这些课程，课程 ID 用逗号隔开（`Lumi.exe --cli courses` 里能看到）；留空学全部 |
| `common.use_cookies` | `true`：用数据文件夹里的 `cookies.txt` 登录，不用账号密码 |
| `common.auto_video` | 是否看视频 / 音频；`false` 时跳过视频，只做章节检测等已开启的任务 |
| `common.auto_documents` / `auto_homework` / `auto_live` | 自动完成课件、作业、直播（`true` / `false`） |
| `tiku.provider` | 答题来源 |
| `tiku.key` / `tiku.tokens` | AI 服务的 API Key / 题库的 TOKEN（加密保存） |
| `notification.provider` / `notification.url` | 运行结束或需要处理时的推送 |
| `common.telemetry` | 匿名统计（`false` 关闭，说明见 [PRIVACY.md](../PRIVACY.md)） |

`Lumi.exe --cli show` 会列出全部设置项，并在后面注明它在设置界面里的名字。只能改已有的设置项，写错名字会提示。

## 账号怎么保存

账号、密码、API Key、TOKEN 和 cookies 加密保存在 `config.ini` / `cookies.txt` 里（`enc:v1:` 开头），Windows 上用 DPAPI 加密（只有当前 Windows 用户能解密）。把数据文件夹复制到别的电脑或别的 Windows 账号下，账号需要重新填写。
