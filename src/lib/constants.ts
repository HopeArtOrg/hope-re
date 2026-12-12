import type { ProtectionMenuProps } from "./components";
import type { LucideIcon } from "@lucide/svelte";

import BrushIcon from "@lucide/svelte/icons/brush";
import Building2Icon from "@lucide/svelte/icons/building-2";
import CarIcon from "@lucide/svelte/icons/car";
import CatIcon from "@lucide/svelte/icons/cat";
import ClockIcon from "@lucide/svelte/icons/clock";
import DogIcon from "@lucide/svelte/icons/dog";
import DropletsIcon from "@lucide/svelte/icons/droplets";
import GaugeIcon from "@lucide/svelte/icons/gauge";
import LandmarkIcon from "@lucide/svelte/icons/landmark";
import LayoutGridIcon from "@lucide/svelte/icons/layout-grid";
import PaletteIcon from "@lucide/svelte/icons/palette";
import PencilIcon from "@lucide/svelte/icons/pencil";
import LayersIcon from "@lucide/svelte/icons/layers";
import TargetIcon from "@lucide/svelte/icons/target";
import UtensilsIcon from "@lucide/svelte/icons/utensils";
import ZapIcon from "@lucide/svelte/icons/zap";

export const MODEL_ALGO_SUFFIX = "_algorithm.onnx";

export const algorithms: {
  value: Exclude<ProtectionMenuProps["algorithm"], undefined>;
  icon: LucideIcon;
  colour: string;
  bgColour: string;
}[] = [
  {
    value: "noise",
    icon: ZapIcon,
    colour: "text-indigo-500/80 dark:text-indigo-400/80",
    bgColour: "bg-indigo-500/5",
  },
  {
    value: "glaze",
    icon: PaletteIcon,
    colour: "text-violet-500/80 dark:text-violet-400/80",
    bgColour: "bg-violet-500/5",
  },
  {
    value: "nightshade",
    icon: TargetIcon,
    colour: "text-rose-500/80 dark:text-rose-400/80",
    bgColour: "bg-rose-500/5",
  },
];

export const glazeStyles: {
  value: Exclude<ProtectionMenuProps["glazeStyle"], undefined>;
  icon: LucideIcon;
}[] = [
  { value: "abstract", icon: LayersIcon },
  { value: "impressionist", icon: BrushIcon },
  { value: "cubist", icon: LayoutGridIcon },
  { value: "sketch", icon: PencilIcon },
  { value: "watercolor", icon: DropletsIcon },
];

export const nightshadeTargets: {
  value: Exclude<ProtectionMenuProps["nightshadeTarget"], undefined>;
  icon: LucideIcon;
}[] = [
  { value: "dog", icon: DogIcon },
  { value: "cat", icon: CatIcon },
  { value: "car", icon: CarIcon },
  { value: "landscape", icon: LandmarkIcon },
  { value: "person", icon: LandmarkIcon },
  { value: "building", icon: Building2Icon },
  { value: "food", icon: UtensilsIcon },
  { value: "abstract", icon: LayersIcon },
];

export const qualityPresets: {
  value: number;
  key: string;
  icon: LucideIcon;
  colour: string;
}[] = [
  {
    value: 0,
    key: "faster",
    icon: ZapIcon,
    colour: "text-emerald-500/70 dark:text-emerald-400/70",
  },
  {
    value: 25,
    key: "fast",
    icon: ZapIcon,
    colour: "text-teal-500/70 dark:text-teal-400/70",
  },
  {
    value: 50,
    key: "default",
    icon: GaugeIcon,
    colour: "text-sky-500/70 dark:text-sky-400/70",
  },
  {
    value: 75,
    key: "slower",
    icon: ClockIcon,
    colour: "text-amber-500/70 dark:text-amber-400/70",
  },
  {
    value: 100,
    key: "slowest",
    icon: ClockIcon,
    colour: "text-rose-500/70 dark:text-rose-400/70",
  },
];
