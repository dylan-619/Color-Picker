<script setup lang="ts">
import { ref, computed, onMounted } from 'vue';
import { getCurrentWindow, LogicalSize, PhysicalPosition } from '@tauri-apps/api/window';
import { load } from '@tauri-apps/plugin-store';
import { useColor } from './composables/useColor';
import { exit } from '@tauri-apps/plugin-process';
import type { ColorFormat } from './types/color';
import ColorWheel from './components/ColorWheel.vue';

const { currentColor, startPicker, copyColor, updateColor } = useColor();

const copiedFormat = ref<ColorFormat | null>(null);
const showManualPicker = ref(false);

const widgetRef = ref<HTMLElement | null>(null);
let resizeObserver: ResizeObserver | null = null;

const toggleManualPicker = () => {
  showManualPicker.value = !showManualPicker.value;
};

onMounted(async () => {
  if (widgetRef.value) {
    resizeObserver = new ResizeObserver((entries) => {
      const entry = entries[0];
      if (entry) {
        const height = entry.target.getBoundingClientRect().height;
        // 15px top padding + 60px bottom shadow space = 75px
        getCurrentWindow().setSize(new LogicalSize(320, Math.ceil(height + 75))).catch(console.error);
      }
    });
    resizeObserver.observe(widgetRef.value);
  }
});

const onWheelColorUpdate = (color: { r: number; g: number; b: number }) => {
  updateColor(color);
};

const getFormatValue = (format: ColorFormat): string => {
  if (!currentColor.value) return '--';
  const { r, g, b } = currentColor.value;
  
  switch (format) {
    case 'hex':
      return `#${r.toString(16).padStart(2, '0')}${g.toString(16).padStart(2, '0')}${b.toString(16).padStart(2, '0')}`.toUpperCase();
    case 'hex8':
      return `#${r.toString(16).padStart(2, '0')}${g.toString(16).padStart(2, '0')}${b.toString(16).padStart(2, '0')}FF`.toUpperCase();
    case 'rgb':
      return `rgb(${r}, ${g}, ${b})`;
    case 'rgba':
      return `rgba(${r}, ${g}, ${b}, 1)`;
    case 'hsl':
    case 'hsla': {
      let rF = r / 255, gF = g / 255, bF = b / 255;
      let max = Math.max(rF, gF, bF), min = Math.min(rF, gF, bF);
      let h = 0, s = 0, l = (max + min) / 2;

      if (max !== min) {
        let d = max - min;
        s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
        switch (max) {
          case rF: h = (gF - bF) / d + (gF < bF ? 6 : 0); break;
          case gF: h = (bF - rF) / d + 2; break;
          case bF: h = (rF - gF) / d + 4; break;
        }
        h /= 6;
      }
      
      const hStr = Math.round(h * 360), sStr = Math.round(s * 100), lStr = Math.round(l * 100);
      return format === 'hsl' 
        ? `hsl(${hStr}, ${sStr}%, ${lStr}%)`
        : `hsla(${hStr}, ${sStr}%, ${lStr}%, 1)`;
    }
    default: return '--';
  }
};

const handleCopy = async (format: ColorFormat) => {
  if (!currentColor.value) return;
  await copyColor(format);
  copiedFormat.value = format;
  setTimeout(() => {
    if (copiedFormat.value === format) {
      copiedFormat.value = null;
    }
  }, 1500);
};

const formatsList: { id: ColorFormat, label: string }[] = [
  { id: 'hex', label: 'HEX' },
  { id: 'hex8', label: 'HEX8' },
  { id: 'rgb', label: 'RGB' },
  { id: 'rgba', label: 'RGBA' },
  { id: 'hsl', label: 'HSL' },
  { id: 'hsla', label: 'HSLA' }
];

const backgroundColor = computed(() => {
  if (!currentColor.value) return '#E5E5EA'; // iOS default light gray
  return `rgb(${currentColor.value.r}, ${currentColor.value.g}, ${currentColor.value.b})`;
});

const shadowColor = computed(() => {
  if (!currentColor.value) return 'rgba(0,0,0,0.1)';
  return `rgba(${currentColor.value.r}, ${currentColor.value.g}, ${currentColor.value.b}, 0.5)`;
});

const appWindow = getCurrentWindow();
const startDrag = async (e: MouseEvent) => {
  const target = e.target as HTMLElement;
  if (!target.closest('.interactive')) {
    await appWindow.startDragging();
  }
};

const quitApp = async () => {
  await exit(0);
};

onMounted(async () => {
  try {
    const store = await load('store.json');
    const pos = await store.get<{x: number, y: number}>('window_position');
    if (pos) {
      await appWindow.setPosition(new PhysicalPosition(pos.x, pos.y));
    }
    let moveTimeout: ReturnType<typeof setTimeout> | null = null;
    await appWindow.onMoved(async ({ payload: position }) => {
      if (moveTimeout) clearTimeout(moveTimeout);
      moveTimeout = setTimeout(async () => {
        await store.set('window_position', { x: position.x, y: position.y });
        await store.save();
      }, 500);
    });
  } catch (e) {
    console.error('Failed to load window position', e);
  }
});
</script>

<template>
  <div class="ios-widget" ref="widgetRef" data-tauri-drag-region @mousedown="startDrag">
    <!-- 头部：颜色大色块与操作按钮 -->
    <div class="header">
      <div class="header-left">
        <div 
          class="large-color-circle interactive" 
          :style="{ backgroundColor, boxShadow: `0 8px 16px -4px ${shadowColor}` }"
          @click="toggleManualPicker"
          title="Manual Color Palette"
        >
          <div v-if="!currentColor" class="empty-icon">
            <svg viewBox="0 0 24 24" width="20" height="20" stroke="#999" stroke-width="2.5" fill="none" stroke-linecap="round" stroke-linejoin="round">
              <path d="m2 22 1-1h3l9-9"></path>
              <path d="M3 21v-3l9-9"></path>
              <path d="m15 6 3.4-3.4a2.1 2.1 0 1 1 3 3L18 9l.4.4a2.1 2.1 0 1 1-3 3l-3.8-3.8a2.1 2.1 0 1 1 3-3l.4.4Z"></path>
            </svg>
          </div>
        </div>
        <div class="header-text" @mousedown="startDrag">
          <span class="title">Color Picker</span>
          <span class="subtitle" v-if="currentColor">⌘⌥C to pick</span>
          <span class="subtitle" v-else>Ready to pick</span>
        </div>
      </div>
      
      <div class="header-actions">
        <button class="action-btn pick-btn interactive" @click="startPicker" title="Pick Color">
          <svg viewBox="0 0 24 24" width="16" height="16" stroke="currentColor" stroke-width="2.5" fill="none" stroke-linecap="round" stroke-linejoin="round">
            <path d="m2 22 1-1h3l9-9"></path>
            <path d="M3 21v-3l9-9"></path>
            <path d="m15 6 3.4-3.4a2.1 2.1 0 1 1 3 3L18 9l.4.4a2.1 2.1 0 1 1-3 3l-3.8-3.8a2.1 2.1 0 1 1 3-3l.4.4Z"></path>
          </svg>
        </button>
        <button class="action-btn quit-btn interactive" @click="quitApp" title="Quit">
          <svg viewBox="0 0 24 24" width="14" height="14" stroke="currentColor" stroke-width="2.5" fill="none" stroke-linecap="round" stroke-linejoin="round">
            <line x1="18" y1="6" x2="6" y2="18"></line>
            <line x1="6" y1="6" x2="18" y2="18"></line>
          </svg>
        </button>
      </div>
    </div>

    <!-- 手动调色盘区域 (展开显示) -->
    <div class="color-wheel-section" :class="{ 'is-open': showManualPicker }">
      <div class="wheel-divider"></div>
      <ColorWheel 
        v-if="currentColor" 
        :r="currentColor.r" 
        :g="currentColor.g" 
        :b="currentColor.b" 
        @update:color="onWheelColorUpdate" 
      />
    </div>

    <!-- 列表区：各格式展示及复制按钮 -->
    <div class="formats-group">
      <div 
        v-for="(fmt, index) in formatsList" 
        :key="fmt.id"
        class="format-row interactive"
        :class="{ 'last-row': index === formatsList.length - 1 }"
        @click="handleCopy(fmt.id)"
      >
        <span class="format-label">{{ fmt.label }}</span>
        <span class="format-val">{{ getFormatValue(fmt.id) }}</span>
        
        <div class="copy-icon" :class="{ 'is-copied': copiedFormat === fmt.id }">
          <svg v-if="copiedFormat === fmt.id" class="check-icon" viewBox="0 0 24 24" width="16" height="16" stroke="currentColor" stroke-width="2.5" fill="none" stroke-linecap="round" stroke-linejoin="round">
            <polyline points="20 6 9 17 4 12"></polyline>
          </svg>
          <svg v-else viewBox="0 0 24 24" width="16" height="16" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round">
            <rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect>
            <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path>
          </svg>
        </div>
      </div>
    </div>
  </div>
</template>

<style>
@import url('https://fonts.googleapis.com/css2?family=SF+Pro+Display:wght@400;500;600&family=JetBrains+Mono:wght@500&display=swap');

html, body, #app {
  margin: 0;
  padding: 0;
  width: 100vw;
  height: 100vh;
  background: transparent !important;
  overflow: hidden;
  display: flex;
  align-items: flex-start;
  justify-content: center;
  padding-top: 15px;
  box-sizing: border-box;
}

:root {
  font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
}

.ios-widget {
  width: 280px;
  background: rgba(250, 250, 253, 0.75);
  backdrop-filter: blur(20px) saturate(180%);
  -webkit-backdrop-filter: blur(20px) saturate(180%);
  border-radius: 24px;
  box-shadow: 
    0 16px 40px rgba(0, 0, 0, 0.15),
    0 4px 12px rgba(0, 0, 0, 0.08),
    inset 0 1px 1px rgba(255, 255, 255, 0.8);
  border: 1px solid rgba(255, 255, 255, 0.4);
  display: flex;
  flex-direction: column;
  padding: 18px;
  box-sizing: border-box;
  position: relative;
  transition: all 0.3s cubic-bezier(0.25, 0.46, 0.45, 0.94);
}

.color-wheel-section {
  max-height: 0;
  opacity: 0;
  overflow: hidden;
  transition: opacity 0.2s ease;
}

.color-wheel-section.is-open {
  max-height: 350px;
  opacity: 1;
}

.wheel-divider {
  height: 1px;
  background: rgba(0, 0, 0, 0.06);
  margin: 12px 0;
  width: 100%;
}

/* 头部设计 */
.header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 18px;
  padding: 0 4px;
}

.header-left {
  display: flex;
  align-items: center;
}

.large-color-circle {
  width: 48px;
  height: 48px;
  border-radius: 24px;
  background-color: #f2f2f7;
  border: 2px solid #ffffff;
  display: flex;
  justify-content: center;
  align-items: center;
  position: relative;
  overflow: hidden;
  transition: transform 0.2s cubic-bezier(0.25, 0.46, 0.45, 0.94), box-shadow 0.3s ease;
  margin-right: 14px;
}

.hidden-color-input {
  position: absolute;
  top: -10px;
  left: -10px;
  width: 100px;
  height: 100px;
  opacity: 0;
  cursor: pointer;
}

.large-color-circle:hover {
  transform: scale(1.08);
}

.large-color-circle:active {
  transform: scale(0.92);
}

.empty-icon {
  display: flex;
  justify-content: center;
  align-items: center;
  background: rgba(255, 255, 255, 0.5);
  width: 100%;
  height: 100%;
  border-radius: 50%;
}

.header-text {
  display: flex;
  flex-direction: column;
}

.title {
  font-size: 16px;
  font-weight: 600;
  color: #1c1c1e;
  letter-spacing: -0.3px;
}

.subtitle {
  font-size: 12px;
  color: #8e8e93;
  margin-top: 2px;
  font-weight: 500;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.action-btn {
  background: rgba(0, 0, 0, 0.04);
  border: none;
  width: 28px;
  height: 28px;
  border-radius: 14px;
  display: flex;
  justify-content: center;
  align-items: center;
  cursor: pointer;
  transition: all 0.2s cubic-bezier(0.25, 0.46, 0.45, 0.94);
}

.pick-btn {
  color: #007aff;
  background: rgba(0, 122, 255, 0.1);
}

.pick-btn:hover {
  background: rgba(0, 122, 255, 0.18);
  transform: translateY(-1px);
}

.pick-btn:active {
  background: rgba(0, 122, 255, 0.25);
  transform: scale(0.9);
}

.quit-btn {
  color: #8e8e93;
}

.quit-btn:hover {
  background: rgba(0, 0, 0, 0.08);
  color: #1c1c1e;
}

.quit-btn:active {
  background: rgba(0, 0, 0, 0.12);
  transform: scale(0.9);
}

/* iOS 风格的列表组 */
.formats-group {
  background: rgba(255, 255, 255, 0.6);
  border-radius: 16px;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.04);
}

.format-row {
  display: flex;
  align-items: center;
  padding: 12px 10px;
  border-bottom: 0.5px solid rgba(0, 0, 0, 0.08);
  cursor: pointer;
  transition: background 0.15s ease;
}

.format-row.last-row {
  border-bottom: none;
}

.format-row:hover {
  background: rgba(255, 255, 255, 0.8);
}

.format-row:active {
  background: rgba(0, 0, 0, 0.05);
}

.format-label {
  font-size: 12.5px;
  font-weight: 600;
  color: #3a3a3c;
  width: 44px; /* Fixed width for alignment */
  flex-shrink: 0;
}

.format-val {
  font-family: 'JetBrains Mono', monospace;
  font-size: 11.5px;
  color: #1c1c1e;
  flex-grow: 1;
  text-align: left;
  margin-left: 6px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.copy-icon {
  color: #c7c7cc;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  border-radius: 6px;
  transition: all 0.2s ease;
}

.format-row:hover .copy-icon {
  color: #007aff; /* iOS blue */
}

.copy-icon.is-copied {
  color: #34c759; /* iOS green */
}

.check-icon {
  animation: scaleIn 0.25s cubic-bezier(0.34, 1.56, 0.64, 1);
}

@keyframes scaleIn {
  from { transform: scale(0.5); opacity: 0; }
  to { transform: scale(1); opacity: 1; }
}
</style>