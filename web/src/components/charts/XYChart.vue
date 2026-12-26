<script setup lang="ts">
// The frame of every chart: two axes with their ticks and titles, a hairline grid, and a
// crosshair which snaps to the values of the data and carries a tooltip. The marks are the
// slot of the chart which uses it.

import { computed, onBeforeUnmount, onMounted, ref, useId } from "vue";

import { type Scale, linearScale, logScale, nearest } from "./scale";

const props = withDefaults(
  defineProps<{
    xDomain: [number, number];
    yDomain: [number, number];
    xLog?: boolean;
    yLog?: boolean;
    xLabel: string;
    yLabel: string;
    /** What the chart shows, for a reader who does not see it. */
    label: string;
    height?: number;
    /** The x values the crosshair snaps to. */
    snap?: ArrayLike<number>;
  }>(),
  { xLog: false, yLog: false, height: 280, snap: () => [] },
);

const MARGIN = { top: 10, right: 16, bottom: 42, left: 58 };

/** The marks are clipped to the plot, by a clip path of an id of this chart alone. */
const clipId = `clip-${useId()}`;

const root = ref<HTMLDivElement | null>(null);
const width = ref(640);
let observer: ResizeObserver | undefined;

onMounted(() => {
  if (root.value === null) {
    return;
  }
  width.value = root.value.clientWidth || width.value;
  observer = new ResizeObserver((entries) => {
    const found = entries[0]?.contentRect.width;
    if (found !== undefined && found > 0) {
      width.value = found;
    }
  });
  observer.observe(root.value);
});
onBeforeUnmount(() => observer?.disconnect());

const inner = computed(() => ({
  left: MARGIN.left,
  right: Math.max(MARGIN.left + 40, width.value - MARGIN.right),
  top: MARGIN.top,
  bottom: props.height - MARGIN.bottom,
}));

const x = computed<Scale>(() =>
  props.xLog
    ? logScale(props.xDomain, [inner.value.left, inner.value.right])
    : linearScale(props.xDomain, [inner.value.left, inner.value.right], 80),
);
const y = computed<Scale>(() =>
  props.yLog
    ? logScale(props.yDomain, [inner.value.bottom, inner.value.top])
    : linearScale(props.yDomain, [inner.value.bottom, inner.value.top], 44),
);

/** The index of the snapped value under the pointer. */
const hover = ref<number | null>(null);

function onMove(event: PointerEvent): void {
  if (props.snap.length === 0 || root.value === null) {
    return;
  }
  const position = event.clientX - root.value.getBoundingClientRect().left;
  hover.value = nearest(props.snap, x.value.invert(position));
}

const crosshair = computed(() => {
  const value = hover.value === null ? undefined : props.snap[hover.value];
  return value === undefined ? null : x.value(value);
});

/** The tooltip keeps to the side of the crosshair which has the room. */
const tooltipStyle = computed(() => {
  if (crosshair.value === null) {
    return {};
  }
  const leftHalf = crosshair.value < (inner.value.left + inner.value.right) / 2;
  return leftHalf
    ? { left: `${crosshair.value + 10}px`, top: `${MARGIN.top}px` }
    : { right: `${width.value - crosshair.value + 10}px`, top: `${MARGIN.top}px` };
});
</script>

<template>
  <div ref="root" class="relative w-full select-none" :style="{ height: `${height}px` }">
    <svg
      :width="width"
      :height="height"
      role="img"
      :aria-label="label"
      class="block overflow-visible text-[11px]"
      @pointermove="onMove"
      @pointerleave="hover = null"
    >
      <g>
        <line
          v-for="tick in y.ticks"
          :key="`gy${tick}`"
          :x1="inner.left"
          :x2="inner.right"
          :y1="y(tick)"
          :y2="y(tick)"
          stroke="var(--chart-grid)"
        />
        <line
          :x1="inner.left"
          :x2="inner.right"
          :y1="inner.bottom"
          :y2="inner.bottom"
          stroke="var(--chart-axis)"
        />
      </g>
      <g fill="var(--chart-ink-2)" class="tabular-nums">
        <text
          v-for="tick in y.ticks"
          :key="`ty${tick}`"
          :x="inner.left - 8"
          :y="y(tick)"
          text-anchor="end"
          dominant-baseline="middle"
        >
          {{ y.format(tick) }}
        </text>
        <g v-for="tick in x.ticks" :key="`tx${tick}`">
          <line
            :x1="x(tick)"
            :x2="x(tick)"
            :y1="inner.bottom"
            :y2="inner.bottom + 4"
            stroke="var(--chart-axis)"
          />
          <text :x="x(tick)" :y="inner.bottom + 16" text-anchor="middle">{{ x.format(tick) }}</text>
        </g>
        <text
          :x="(inner.left + inner.right) / 2"
          :y="height - 6"
          text-anchor="middle"
          class="text-xs"
        >
          {{ xLabel }}
        </text>
        <text
          :transform="`translate(12 ${(inner.top + inner.bottom) / 2}) rotate(-90)`"
          text-anchor="middle"
          class="text-xs"
        >
          {{ yLabel }}
        </text>
      </g>
      <clipPath :id="clipId">
        <rect
          :x="inner.left"
          :y="inner.top - 6"
          :width="inner.right - inner.left"
          :height="inner.bottom - inner.top + 6"
        />
      </clipPath>
      <slot :x="x" :y="y" :inner="inner" :hover="hover" :clip="`url(#${clipId})`" />
      <line
        v-if="crosshair !== null"
        :x1="crosshair"
        :x2="crosshair"
        :y1="inner.top"
        :y2="inner.bottom"
        stroke="var(--chart-ink-2)"
        stroke-dasharray="2 3"
        pointer-events="none"
      />
    </svg>
    <div
      v-if="hover !== null && crosshair !== null && $slots.tooltip"
      class="pointer-events-none absolute z-10 rounded-md border border-slate-200 bg-white/95 px-2.5 py-1.5 text-xs whitespace-nowrap text-slate-700 shadow-sm dark:border-slate-700 dark:bg-slate-900/95 dark:text-slate-200"
      :style="tooltipStyle"
    >
      <slot name="tooltip" :index="hover" />
    </div>
  </div>
</template>
