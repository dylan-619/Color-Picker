import { ref, onMounted, onUnmounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { load } from '@tauri-apps/plugin-store';
import type { RgbColor, ColorFormat } from '../types/color';

export function useColor() {
  const currentColor = ref<RgbColor | null>(null);
  const copied = ref(false);
  const currentFormat = ref<ColorFormat>('hex');
  
  let unlistenSelected: UnlistenFn | null = null;
  let unlistenCopied: UnlistenFn | null = null;
  let copyTimeout: ReturnType<typeof setTimeout> | null = null;
  
  const initStore = async () => {
    try {
      const store = await load('store.json');
      const savedColor = await store.get<RgbColor>('current_color');
      if (savedColor) {
        currentColor.value = savedColor;
      }
      const savedFormat = await store.get<ColorFormat>('current_format');
      if (savedFormat) {
        currentFormat.value = savedFormat;
      }
    } catch (e) {
      console.error('Failed to load store:', e);
    }
  };

  const saveColor = async (color: RgbColor) => {
    try {
      const store = await load('store.json');
      await store.set('current_color', color);
      await store.save();
    } catch (e) {
      console.error('Failed to save color:', e);
    }
  };

  const setFormat = async (format: ColorFormat) => {
    currentFormat.value = format;
    try {
      const store = await load('store.json');
      await store.set('current_format', format);
      await store.save();
    } catch (e) {
      console.error('Failed to save format:', e);
    }
  };

  const startPicker = async () => {
    try {
      await invoke('start_picker');
    } catch (e) {
      console.error('Failed to start picker:', e);
    }
  };

  const copyColor = async (format?: ColorFormat) => {
    if (!currentColor.value) return;
    try {
      await invoke('copy_color', { format: format || currentFormat.value });
    } catch (e) {
      console.error('Failed to copy color:', e);
    }
  };

  onMounted(async () => {
    await initStore();

    unlistenSelected = await listen<RgbColor>('picker://selected', (event) => {
      currentColor.value = event.payload;
      saveColor(event.payload);
      // Automatically copy with current format on selection
      copyColor(currentFormat.value);
    });

    unlistenCopied = await listen('clipboard://copied', () => {
      copied.value = true;
      if (copyTimeout) clearTimeout(copyTimeout);
      copyTimeout = setTimeout(() => {
        copied.value = false;
      }, 1500);
    });
  });

  onUnmounted(() => {
    if (unlistenSelected) unlistenSelected();
    if (unlistenCopied) unlistenCopied();
    if (copyTimeout) clearTimeout(copyTimeout);
  });

  const updateColor = (color: RgbColor) => {
    currentColor.value = color;
    saveColor(color);
  };

  return {
    currentColor,
    copied,
    currentFormat,
    startPicker,
    copyColor,
    setFormat,
    updateColor
  };
}
