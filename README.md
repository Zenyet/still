<p align="center">
  <img src="assets/app_icon.png" width="128" height="128" alt="Still App Icon" />
</p>

<h1 align="center">Still</h1>

<p align="center">
  一款极简克制的桌面状态栏喝水与久坐提醒应用，基于 Rust 与 <a href="https://github.com/DEEIX-AI/cpui">CPUI</a> 构建。<br/>
  支持 <strong>macOS</strong>、<strong>Windows</strong> 与 <strong>Linux</strong>。
</p>

---

## 特性亮点

- **常驻状态栏，不占 Dock / 任务栏**：轻量原生后台运行，状态栏实时显示距下次提醒的等宽倒计时，并随当前进度动态切换 3D 水杯水位与小猫姿态。
- **实时 60fps 3D 玻璃水杯**：内置 4 款 3D 晶莹器皿（**玻璃杯 / 马克杯 / 随行杯 / 茶杯**），杯内水波与气泡随今日饮水进度实时起伏；支持主面板点击水杯快速切换，提供 `+150 ml`、`+50 ml` 与 `倒回去` 撤销操作。
- **7 个品种 3D 小猫陪伴起身**：内置 **橘猫 / 三花 / 狸花 / 美短 / 奶牛 / 暹罗 / 布偶** 7 个品种，每个品种均包含「坐卧 → 站立 → 伸懒腰」3 种姿态并随今日起身进度平滑过渡；起身时自动进入活动倒计时，结束后提醒就坐。
- **科学节律方案 + 自定义微调**：内置「平衡办公」「番茄护眼」「深度专注」「轻度补水」4 套科学预设，也可逐项一键切换自定义数值，修改设置或重启应用均保留当日进度与倒计时。
- **沉浸式提醒浮窗**：到点于屏幕右上角轻柔浮现，不抢占当前窗口输入焦点，浮窗同步展示当前选中的 3D 水杯水位 / 3D 小猫姿态，支持一键记录喝水或开始起身。
- **纯中性浅色 / 深色模式**：跟随系统或手动切换，无多余装饰边框与视觉噪声。

---

## 快捷键（主面板打开时）

| 快捷键 | 功能 |
| :--- | :--- |
| `⌘ D` / `Ctrl D` | 记录一次常规饮水（默认 `+150 ml`） |
| `⌘ S` / `Ctrl S` | 开始起身活动 / 提前结束并回去坐 |
| `⌘ P` / `Ctrl P` | 暂停 / 恢复提醒 |
| `⌘ ,` / `Ctrl ,` | 打开偏好设置 |
| `Esc` | 关闭主面板 / 忽略当前浮窗 |

---

## 下载安装包

前往 [Releases](https://github.com/Zenyet/still/releases) 页面下载对应平台的预编译安装包：

| 平台 | 安装包 |
| :--- | :--- |
| **macOS (Apple Silicon / Intel)** | `Still-macos-arm64.dmg` / `Still-macos-x86_64.dmg` |
| **Windows (x64)** | `Still-windows-x86_64.zip` |
| **Linux (x64)** | `still-linux-x86_64.deb` / `Still-linux-x86_64.tar.gz` |

> **macOS 首次打开提示**：由于目前为自签名构建，若系统提示「无法验证开发者」，请右键 `Still.app` 选择「打开」，或在终端执行 `xattr -cr /Applications/Still.app`。

---

## 本地构建与打包

需要安装 Rust 工具链（Edition 2024，建议 Rust 1.85+）：

```bash
# 运行开发版
cargo run

# macOS 打包 Still.app（输出至 dist/Still.app）
./scripts/package_macos.sh

# 渲染视觉验收截图（输出至 qa_renders/）
cargo run --example render_qa
```

### 数据持久化路径

- **macOS**：`~/Library/Application Support/Still/state.json`
- **Windows**：`%APPDATA%\Still\state.json`
- **Linux**：`~/.config/still/state.json`

---

## 自动发布（GitHub Actions）

仓库已内置 [`.github/workflows/release.yml`](.github/workflows/release.yml)，推送 `v*` 标签（例如 `git tag v0.0.1 && git push origin v0.0.1`）或在 GitHub Actions 页面手动触发 `Release` 工作流，即可自动编译并发布 macOS、Windows、Linux 三大平台安装包到 GitHub Releases。

---

## License

MIT
