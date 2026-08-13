<div align="center">
  <img src="app-icon.png" width="128" height="128" alt="Color Picker Icon" />
  <h1>🎨 Color Picker</h1>
  <p>A sleek, lightning-fast, and native-feeling color picker tool designed for macOS.</p>
</div>

---

## 🌟 Introduction

**Color Picker** is an ultra-modern, glassmorphic color utility built for designers and developers. Crafted with **Tauri 2.0**, **Vue 3**, and **TypeScript**, it perfectly blends into the macOS ecosystem by utilizing native private APIs for stunning translucent window effects (Vibrancy) and adaptive squircle window resizing.

Whether you need to quickly sample a color from your screen or dial in the perfect HSL value via the spherical color wheel, Color Picker provides a frictionless, premium experience.

## 📸 Screenshots

<div align="center">
  <img src="ScreenShot_1.png" width="45%" alt="Screenshot 1" style="margin-right: 2%; border-radius: 12px; box-shadow: 0 8px 24px rgba(0,0,0,0.12);" />
  <img src="ScreenShot_2.png" width="45%" alt="Screenshot 2" style="border-radius: 12px; box-shadow: 0 8px 24px rgba(0,0,0,0.12);" />
</div>

## ✨ Features

- 🧊 **Apple-Native Glassmorphism**: Utilizes macOS native window vibrancy for a stunning, borderless translucent widget feel.
- ⌨️ **Global Shortcut**: Instantly summon or hide the color picker from anywhere using `Cmd + Option + C`.
- 🎡 **Dynamic Color Wheel**: An interactive, custom-built spherical color wheel for fine-tuning Hue, Saturation, and Lightness.
- 📏 **Adaptive Window Sizing**: The underlying physical OS window dynamically shrinks and expands to perfectly hug the UI content down to the pixel.
- 📋 **Multi-Format Export**: One-click copy for **HEX, HEX8, RGB, RGBA, HSL, and HSLA** formats.
- ⚡ **Lightweight & Fast**: Powered by Rust and Tauri, offering incredible performance with a tiny memory footprint compared to Electron apps.

## 🚀 Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) (v16+)
- [pnpm](https://pnpm.io/)
- [Rust](https://www.rust-lang.org/tools/install) (for Tauri compilation)

### Installation & Development

1. Clone the repository:
   ```bash
   git clone https://github.com/yourusername/color-picker.git
   cd color-picker
   ```

2. Install frontend dependencies:
   ```bash
   pnpm install
   ```

3. Start the development server:
   ```bash
   pnpm tauri dev
   ```

### Building for Production

To compile a highly optimized release binary (`.dmg` and `.app` for macOS):

```bash
pnpm tauri build
```
The compiled artifacts will be located in `src-tauri/target/release/bundle/macos/`.

## 🛠️ Technology Stack

- **Framework**: [Tauri v2](https://v2.tauri.app/) (Rust)
- **Frontend**: [Vue 3](https://vuejs.org/) + Composition API
- **Styling**: Native CSS (Flexbox, CSS Transitions, Glassmorphism)
- **Language**: TypeScript

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

<div align="center">
  <i>(中文介绍)</i>
</div>

## 🌟 简介

**Color Picker** 是一款专为设计师和开发者打造的超现代、原生级 macOS 取色器工具。它基于 **Tauri 2.0**、**Vue 3** 和 **TypeScript** 构建，并深度调用了 macOS 原生私有 API 实现了惊艳的全透明毛玻璃背景效果，完美融入苹果生态。

无论是从屏幕上快速吸取颜色，还是通过球形色轮微调 HSL 色值，它都能为你提供丝滑、无感的沉浸式体验。

## 📸 应用截图

<div align="center">
  <img src="ScreenShot_1.png" width="45%" alt="Screenshot 1" style="margin-right: 2%; border-radius: 12px; box-shadow: 0 8px 24px rgba(0,0,0,0.12);" />
  <img src="ScreenShot_2.png" width="45%" alt="Screenshot 2" style="border-radius: 12px; box-shadow: 0 8px 24px rgba(0,0,0,0.12);" />
</div>

## ✨ 核心特性

- 🧊 **极致毛玻璃质感**：基于 macOS 原生 Vibrancy 视窗，无边框设计，全透明背景。
- ⌨️ **全局快捷键**：无论在任何软件中，按下 `Cmd + Option + C` 即可秒呼出或隐藏。
- 🎡 **动态球形色轮**：纯手工打造的交互式色轮，支持精准控制色相、饱和度和亮度。
- 📏 **完美自适应窗口**：底层物理窗口采用 `ResizeObserver` 实时监听 UI 高度，像素级自适应伸缩，告别画面裁切。
- 📋 **多格式一键复制**：提供 HEX、HEX8、RGB、RGBA、HSL、HSLA 全格式支持。
- ⚡ **极致轻量**：告别臃肿的 Electron，由 Rust + Tauri 驱动，极低的内存占用和极快的启动速度。
