# PicoView 📷

[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

> 灵感源自经典 **Google Picasa Photo Viewer**。采用纯 **Rust + GPUI** 构建的原生 GPU 加速、秒开、无边框全屏遮罩照片查看器。

---

## 🌟 核心特性与设计理念

PicoView 摒弃了传统看图软件沉重的“相册大厅”与 WebView/Electron 渲染开销，完全基于 Zed 的 **GPUI** 原生 GPU 渲染框架实现**“即点即看、极速纯粹”**的系统级看图体验：

1. **全屏遮罩 Lightbox 体验（告别虚拟桌面切换）**：
   - 采用原生级无边框屏幕遮罩（Borderless Overlay Mask），**完全留在当前桌面工作区**，杜绝 macOS 原生 Spaces 全屏长达 500ms 的滑屏顿挫。
   - 原生窗口高斯模糊背景（`WindowBackgroundAppearance::Blurred`）叠加柔和照片环境光（`ambient_bg`），突出焦点照片并保持首页与预览页一致的通透毛玻璃观感。
   - 从首页进入预览时先完成首张图片解码再切换视图，切图期间保留过渡环境光，彻底避免闪屏。

2. **纯原生 GPU 渲染管线与内存优化**：
   - 彻底移除 Node.js、Svelte 与 Tauri/WebView，单二进制启动，冷启动与渲染由 GPUI Metal/GPU 管线直接驱动。
   - `picoview-core` 专为同级照片扫描优化，仅读取文件元数据，秒级完成同级照片扫描与排序。
   - **分级解码与按需高清**：默认以长边 `2400px` 上限解码静态图用于适配屏幕展示（避免几十兆像素原图直接占满 CPU/GPU 内存），放大超过 `1.25x` 或复制到剪贴板时自动切换 1:1 原图。
   - **相邻预加载与连翻防抖**：保留最近 3 张解码缓存并延迟预加载前后邻图；长按方向键连翻时自动防抖跳过中间帧，兼顾零延迟翻页与低内存占用。
   - 后台线程异步解码大图与 `128px` 胶片缩略图，自动识别 **EXIF Orientation** 方向并支持动态 GIF / WebP 动画。

3. **丝滑交互与经典 Picasa 功能**：
   - **缩放与拖拽平移**：支持鼠标滚轮/触控板无级缩放、`+` / `-` 缩放、双击切换 1:1 / 2.5x，放大后可拖拽平移。
   - **无损旋转与自动适配**：支持 `R` / `Shift + R` 顺逆时针 90° 旋转，旋转后自动适配屏幕安全边界。
   - **胶片导轨抽屉**：按 `T` 键随时展开/收起底部悬浮胶片导轨，打开即自动定位到当前照片并按可视区加载缩略图，支持滚轮横向滚动快速跳转。
   - **EXIF 拍摄参数面板**：按 `I` 键查看相机型号、镜头、光圈、快门、ISO、焦距与拍摄时间。
   - **近期浏览与系统集成**：近期浏览记录持久化于系统本地数据目录（`PicoView/recents.json`），支持拖拽文件/文件夹打开、`⌘O` / `Ctrl+O` 选择图片、`⌘C` / `Ctrl+C` 复制图像到剪贴板、`Delete` / `Backspace` 确认后移入系统回收站。

---

## ⌨️ 快捷键速查表

| 操作 | 快捷键 / 鼠标动作 |
| :--- | :--- |
| **退出预览 / 关闭窗口** | `Esc` / `L` / 点击右上角 `✕` / 底栏关闭按钮 |
| **直接退出应用** | `⌘Q`（macOS）/ `Ctrl + Q`（Windows/Linux） |
| **下一张 / 上一张** | `→` / `Space` / `PageDown` 或 `←` / `PageUp` / 侧边导航箭头 |
| **放大 / 缩小** | 鼠标滚轮 / 触控板 / `↑` / `↓` / `+` / `-` / 底栏缩放按钮 |
| **适应屏幕 / 1:1 切换** | `0` / `F` / 鼠标双击图片 |
| **顺时针 / 逆时针旋转** | `R` / `Shift + R` |
| **胶片导轨（缩略图抽屉）** | `T`（展开 / 收起） |
| **EXIF 拍摄参数面板** | `I`（打开 / 关闭） |
| **复制图片到剪贴板** | `⌘C`（macOS）/ `Ctrl + C`（Windows/Linux） |
| **打开新图片** | `⌘O`（macOS）/ `Ctrl + O`（Windows/Linux） |
| **移入系统回收站** | `Delete` / `Backspace` |

---

## 📁 目录架构

```text
PicoView/
├── Cargo.toml                    # Rust Workspace 根配置
├── app-icon.svg                  # Picasa 风格彩色光圈图标
├── assets/
│   └── icons/                    # 各平台打包图标资源 (.icns, .ico, .png)
└── crates/
    ├── picoview-core/            # 纯核心库 (无 UI 依赖)
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs            # 模块导出定义
    │       ├── models.rs         # 核心模型 (MediaItem, ExifData, RecentItem, OpenTarget)
    │       ├── scanner.rs        # 同级目录扫描、排序与字节格式化
    │       ├── exif.rs           # EXIF 拍摄参数与方向解析 (kamadak-exif)
    │       └── recents.rs        # 本地近期浏览记录持久化 (recents.json)
    └── picoview-app/             # GPUI 原生桌面应用
        ├── Cargo.toml            # 启用 gpui runtime_shaders，免额外 MetalToolchain 依赖
        └── src/
            ├── main.rs           # GPUI 应用入口、无边框窗口配置与系统文件打开事件
            ├── assets.rs         # 内嵌 SVG 图标资源
            ├── image_loader.rs   # 后台图像解码、EXIF 方向校正、环境光、分级缩放与缩略图
            ├── app_state.rs      # 应用状态管理、缓存预加载与键盘/拖拽事件分发
            └── views/
                ├── mod.rs        # 主题配色定义
                ├── welcome.rs    # 极简起始页 (近期浏览与文件选择)
                ├── viewer.rs     # 核心看图视口 (平移、缩放、翻页、旋转、环境光)
                ├── filmstrip.rs  # 底部悬浮胶片导轨 (可视区按需加载与自动居中定位)
                ├── toolbar.rs    # 经典悬浮控制底栏
                └── exif_panel.rs # 拍摄参数悬浮面板
```

---

## 🚀 启动与构建

### 环境要求
- **Rust**: 1.85+ (`cargo --version`)
- macOS 无需完整 Xcode `MetalToolchain`（已通过 `gpui` 的 `runtime_shaders` 特性支持仅安装 Command Line Tools 直接编译运行）。

### 1. 本地开发运行
```bash
cargo run -p picoview-app
```

直接带参数测试查看单张照片或目录：
```bash
cargo run -p picoview-app -- /path/to/your/photo.jpg
```

### 2. 运行单元测试与构建 Release / macOS 安装包
```bash
cargo test --workspace
cargo build --release -p picoview-app

# macOS 打包 PicoView.app 与 .dmg 安装镜像（含图标与图片文件关联）
bash scripts/package-macos.sh
```

输出产物：
- **二进制**：`target/release/picoview`（Windows 下为 `target/release/picoview.exe`）
- **macOS 安装包**：`target/release/bundle/PicoView.app` 与 `target/release/bundle/PicoView_<version>_<arch>.dmg`

---

## 📄 支持格式

- `.jpg`, `.jpeg`, `.png`, `.webp`（含动图）, `.gif`（含动图）, `.bmp`, `.tiff`, `.tif`

---

## 📜 开源协议

本项目基于 [Apache License 2.0](LICENSE) 协议开源。
