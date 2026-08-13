<template>
  <div class="color-wheel-container" @mousedown.stop>
    <div 
      class="wheel" 
      ref="wheelRef"
      @mousedown="startDragWheel"
      @touchstart="startDragWheel"
    >
      <div 
        class="wheel-thumb" 
        :style="{ transform: `translate(${thumbX}px, ${thumbY}px)`, backgroundColor: currentColorHex }"
      ></div>
    </div>
    <div class="lightness-slider-container">
      <input 
        type="range" 
        min="0" 
        max="100" 
        v-model.number="lightness"
        class="lightness-slider"
        :style="{ background: lightnessGradient }"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted, nextTick } from 'vue';

const props = defineProps<{
  r: number;
  g: number;
  b: number;
}>();

const emit = defineEmits<{
  (e: 'update:color', color: { r: number; g: number; b: number }): void;
}>();

const wheelRef = ref<HTMLElement | null>(null);

// Internal state in HSL
const hue = ref(0);
const saturation = ref(100);
const lightness = ref(50);

// For the thumb position
const thumbX = ref(0);
const thumbY = ref(0);

const hslToRgb = (h: number, s: number, l: number) => {
  s /= 100;
  l /= 100;
  const k = (n: number) => (n + h / 30) % 12;
  const a = s * Math.min(l, 1 - l);
  const f = (n: number) => l - a * Math.max(-1, Math.min(k(n) - 3, Math.min(9 - k(n), 1)));
  return {
    r: Math.round(255 * f(0)),
    g: Math.round(255 * f(8)),
    b: Math.round(255 * f(4))
  };
};

const rgbToHsl = (r: number, g: number, b: number) => {
  r /= 255; g /= 255; b /= 255;
  const max = Math.max(r, g, b), min = Math.min(r, g, b);
  let h = 0, s = 0, l = (max + min) / 2;
  if (max !== min) {
    const d = max - min;
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
    switch (max) {
      case r: h = (g - b) / d + (g < b ? 6 : 0); break;
      case g: h = (b - r) / d + 2; break;
      case b: h = (r - g) / d + 4; break;
    }
    h /= 6;
  }
  return { h: h * 360, s: s * 100, l: l * 100 };
};

// Sync from props
watch(() => [props.r, props.g, props.b], ([newR, newG, newB]) => {
  const current = hslToRgb(hue.value, saturation.value, lightness.value);
  if (Math.abs(current.r - newR) > 2 || Math.abs(current.g - newG) > 2 || Math.abs(current.b - newB) > 2) {
    const hsl = rgbToHsl(newR, newG, newB);
    hue.value = hsl.h || 0;
    saturation.value = hsl.s || 0;
    lightness.value = hsl.l || 0;
    nextTick(() => { updateThumbFromHsl(); });
  }
}, { immediate: true });

const currentColorHex = computed(() => {
  const rgb = hslToRgb(hue.value, saturation.value, lightness.value);
  return `#${rgb.r.toString(16).padStart(2, '0')}${rgb.g.toString(16).padStart(2, '0')}${rgb.b.toString(16).padStart(2, '0')}`;
});

const lightnessGradient = computed(() => {
  const c1 = hslToRgb(hue.value, saturation.value, 0);
  const c2 = hslToRgb(hue.value, saturation.value, 50);
  const c3 = hslToRgb(hue.value, saturation.value, 100);
  const rgb1 = `${c1.r},${c1.g},${c1.b}`;
  const rgb2 = `${c2.r},${c2.g},${c2.b}`;
  const rgb3 = `${c3.r},${c3.g},${c3.b}`;
  return `linear-gradient(to right, rgb(${rgb1}), rgb(${rgb2}), rgb(${rgb3}))`;
});

const updateColor = () => {
  emit('update:color', hslToRgb(hue.value, saturation.value, lightness.value));
};

watch(lightness, () => {
  updateColor();
});

const updateFromEvent = (clientX: number, clientY: number) => {
  if (!wheelRef.value) return;
  const rect = wheelRef.value.getBoundingClientRect();
  const centerX = rect.left + rect.width / 2;
  const centerY = rect.top + rect.height / 2;
  
  let x = clientX - centerX;
  let y = clientY - centerY;
  
  const radius = Math.sqrt(x*x + y*y);
  const maxRadius = rect.width / 2;
  
  // Constrain to circle
  if (radius > maxRadius) {
    x = x * (maxRadius / radius);
    y = y * (maxRadius / radius);
  }
  
  thumbX.value = x;
  thumbY.value = y;
  
  let angle = Math.atan2(y, x) * (180 / Math.PI) + 90;
  if (angle < 0) angle += 360;
  
  hue.value = angle;
  saturation.value = Math.min(100, (Math.sqrt(x*x + y*y) / maxRadius) * 100);
  
  updateColor();
};

const updateThumbFromHsl = () => {
  if (!wheelRef.value) return;
  const rect = wheelRef.value.getBoundingClientRect();
  const maxRadius = rect.width / 2;
  const r = (saturation.value / 100) * maxRadius;
  const rad = (hue.value - 90) * (Math.PI / 180);
  thumbX.value = r * Math.cos(rad);
  thumbY.value = r * Math.sin(rad);
};

const onDrag = (e: MouseEvent | TouchEvent) => {
  e.preventDefault();
  const clientX = 'touches' in e ? (e as TouchEvent).touches[0].clientX : (e as MouseEvent).clientX;
  const clientY = 'touches' in e ? (e as TouchEvent).touches[0].clientY : (e as MouseEvent).clientY;
  updateFromEvent(clientX, clientY);
};

const stopDrag = () => {
  window.removeEventListener('mousemove', onDrag);
  window.removeEventListener('mouseup', stopDrag);
  window.removeEventListener('touchmove', onDrag);
  window.removeEventListener('touchend', stopDrag);
};

const startDragWheel = (e: MouseEvent | TouchEvent) => {
  e.preventDefault();
  onDrag(e);
  window.addEventListener('mousemove', onDrag);
  window.addEventListener('mouseup', stopDrag);
  window.addEventListener('touchmove', onDrag, { passive: false });
  window.addEventListener('touchend', stopDrag);
};

onMounted(() => {
  setTimeout(() => updateThumbFromHsl(), 100);
});

onUnmounted(() => {
  stopDrag();
});
</script>

<style scoped>
.color-wheel-container {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 20px;
  padding: 16px 0;
  width: 100%;
  box-sizing: border-box;
}

.wheel {
  width: 150px;
  height: 150px;
  border-radius: 50%;
  background: conic-gradient(
    from 90deg,
    red,
    magenta,
    blue,
    cyan,
    lime,
    yellow,
    red
  );
  position: relative;
  box-shadow: inset 0 0 0 2px rgba(0,0,0,0.05), 0 4px 12px rgba(0,0,0,0.1);
  display: flex;
  justify-content: center;
  align-items: center;
  cursor: crosshair;
}

/* Add white radial gradient for saturation from center */
.wheel::after {
  content: '';
  position: absolute;
  top: 0; left: 0; right: 0; bottom: 0;
  border-radius: 50%;
  background: radial-gradient(circle closest-side, #ffffff, transparent);
  pointer-events: none;
}

.wheel-thumb {
  width: 24px;
  height: 24px;
  border-radius: 50%;
  border: 3px solid #ffffff;
  box-shadow: 0 2px 6px rgba(0,0,0,0.3);
  position: absolute;
  z-index: 10;
  pointer-events: none;
}

.lightness-slider-container {
  width: 100%;
  padding: 0 16px;
  box-sizing: border-box;
}

.lightness-slider {
  -webkit-appearance: none;
  width: 100%;
  height: 16px;
  border-radius: 8px;
  outline: none;
  box-shadow: inset 0 1px 3px rgba(0,0,0,0.2);
}

.lightness-slider::-webkit-slider-thumb {
  -webkit-appearance: none;
  appearance: none;
  width: 24px;
  height: 24px;
  border-radius: 50%;
  background: #ffffff;
  border: 1px solid rgba(0,0,0,0.1);
  box-shadow: 0 2px 6px rgba(0,0,0,0.2);
  cursor: pointer;
}
</style>
