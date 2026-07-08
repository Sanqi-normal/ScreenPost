# GlassFX — 桌面选区风格化后处理

对屏幕选定区域叠加实时视觉效果（类似 Instagram 滤镜作用于桌面），使用 Tauri 2 + wgpu 22 + WGSL 着色器。

## 用法

```bash
npm install
npm run tauri dev
```

首次启动后，会出现一个半透明带蓝框的选区窗口。面板在右上角。

### 模式切换

| 快捷键 | 说明 |
|--------|------|
| `Ctrl+Alt+E` | 切换编辑模式 / 穿透模式 |

- **编辑模式**: 选区可拖拽、缩放，控制面板可交互
- **穿透模式**: 选区窗口穿透鼠标，面板半透明，方便查看效果

### 选区操控

- 拖拽选区边缘/角上的蓝色圆点调整大小
- 拖拽选区内部移动位置
- 选区与屏幕内容保持 1:1 像素对应

### 控制面板

面板包含以下调节项：

| 参数 | 范围 | 作用 |
|------|------|------|
| 亮度 | 0–3 | Brightness |
| 对比度 | 0–3 | Contrast |
| 饱和度 | 0–2 | Saturation |
| 色相偏移 | 0–360° | Hue shift |
| Gamma | 0.1–4 | Gamma 校正 |
| 曝光 | -2–2 | Exposure (EV) |
| 色调映射 | 0/1/2 | Off / Reinhard / ACES |
| 像素化 | 1–50 | Pixelate 块大小 |
| 色调分离 | 2–32 | Posterize 色阶数 |
| 暗角 | 0–1 | Vignette 强度 |
| 噪点 | 0–0.5 | Film grain |
| 色差 | 0–10 | Chromatic aberration (px偏移) |
| 扫描线 | 0–1 | Scanline 强度 |
| 模糊 | 0–5 | Box blur (px半径) |
| 锐化 | 0–2 | Sharpen 强度 |
| 不透明度 | 0–1 | 整体透明度 |
| 色调 RGB | 0–1 | Tint 颜色 |
| 色调强度 | 0–1 | Tint 混合比 |

- **上传 WGSL**: 加载自定义片元着色器，要求至少包含 `fn fs_main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32>`
- **重置着色器**: 恢复内置着色器

### 预设

- 面板下部可输入预设名称点"保存"
- 下拉菜单加载已保存的预设
- 预设存储在 `{app_config_dir}/presets/` 下

## 架构

```
src-tauri/
├── src/
│   ├── main.rs           # bin 入口
│   ├── lib.rs            # AppState, 渲染线程, 快捷键
│   ├── config.rs         # EffectParams, Preset, 序列化
│   ├── error.rs          # 统一错误类型
│   ├── window_mode.rs    # Edit/PassThrough 模式
│   ├── ipc.rs            # Tauri commands
│   ├── gfx/
│   │   ├── context.rs    # wgpu 设备/初始化
│   │   ├── renderer.rs   # 全屏三角形渲染管线 + capture 纹理
│   │   ├── uniforms.rs   # GPU uniform 布局
│   │   ├── shader_manager.rs  # WGSL 校验/热加载
│   │   └── capture.rs    # DXGI Desktop Duplication 屏幕捕捉
│   └── presets/
│       └── mod.rs        # 预设持久化
├── shaders/
│   ├── fullscreen.wgsl   # 全屏顶点着色器
│   └── super_effect.wgsl # 核心片元着色器 (所有效果)
└── tests/
    ├── uniforms.rs       # uniform 布局 + 取值测试
    └── shader.rs          # WGSL 校验测试

src/
├── main.ts               # 选区交互, IPC 上传
├── ipc.ts                # Tauri command 类型封装
├── state.ts              # 响应式 Store
├── styles.css            # 深色玻璃风格 UI
├── state.test.ts         # Store 单元测试
└── components/
    ├── control-panel.ts  # 面板组件
    ├── param-slider.ts   # 滑块组件
    └── preset-manager.ts # 预设管理组件
```

## 平台要求

- **Windows 10+** (DXGI Desktop Duplication API)
- Rust 1.77+
- Node.js 18+

## 构建

```bash
npm run tauri build
```

## 技术说明

- **双 bind group**: group 0 = uniform buffer, group 1 = capture texture + sampler
- **1:1 像素映射**: 根据窗口位置/大小 + 捕捉尺寸计算 UV 偏移，保证选区与对应屏幕内容精确对齐
- **窗口排除**: 使用 `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` 避免捕获到自身渲染画面造成无限递归
- **BGRA→RGBA**: DXGI 返回 BGRA8 数据，CPU 端交换字节后以上传至 Rgba8Unorm 纹理
- **着色器热加载**: 支持运行时替换 WGSL，经 naga 校验后重建管线
