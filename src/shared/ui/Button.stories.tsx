import type { Meta, StoryObj } from "@storybook/react-vite";
import { FolderOpen } from "lucide-react";
import { Button } from "./Button";

const meta = {
  title: "Atomic Design/Atoms/Button",
  component: Button,
  args: { children: "Choose folder", icon: <FolderOpen size={16} /> },
} satisfies Meta<typeof Button>;

export default meta;
type Story = StoryObj<typeof meta>;

export const Quiet: Story = {};
export const Primary: Story = { args: { variant: "primary", children: "Forge icon" } };
