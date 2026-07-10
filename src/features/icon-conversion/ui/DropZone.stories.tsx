import type { Meta, StoryObj } from "@storybook/react-vite";
import { DropZone } from "./DropZone";

const meta = {
  title: "Atomic Design/Molecules/Drop Zone",
  component: DropZone,
  args: { sourcePath: "", isDragging: false, onBrowse: () => undefined },
  parameters: { layout: "padded" },
} satisfies Meta<typeof DropZone>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Empty: Story = {};
export const Dragging: Story = { args: { isDragging: true } };
