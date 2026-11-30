"use client";

import { useState } from "react";

import {
  HAlert,
  HAvatar,
  HBadge,
  HButton,
  HCard,
  HCheckbox,
  HKbd,
  HSeparator,
  HSwitch,
  HTabs,
} from "./primitives";

function ButtonDemo() {
  return (
    <div className="flex flex-wrap items-center justify-center gap-2">
      <HButton>Save changes</HButton>
      <HButton variant="secondary">Secondary</HButton>
      <HButton variant="outline">Outline</HButton>
      <HButton variant="ghost">Ghost</HButton>
      <HButton variant="destructive">Delete</HButton>
    </div>
  );
}

function BadgeDemo() {
  return (
    <div className="flex flex-wrap gap-2">
      <HBadge>Stable</HBadge>
      <HBadge variant="secondary">Beta</HBadge>
      <HBadge variant="outline">v0.1.0</HBadge>
      <HBadge variant="destructive">Deprecated</HBadge>
    </div>
  );
}

function CardDemo() {
  return (
    <HCard
      title="Deploy your build"
      description="Ship a signed binary to every platform in one step."
      footer={
        <div className="flex gap-2">
          <HButton variant="outline">Cancel</HButton>
          <HButton>Deploy</HButton>
        </div>
      }
    >
      <div className="w-[320px] max-w-full text-sm">Targets: macOS, Linux, Windows</div>
    </HCard>
  );
}

function AlertDemo() {
  return (
    <div className="flex w-full max-w-md flex-col gap-3">
      <HAlert
        title="Update available"
        description="hyuskui 0.2 adds Tabs and Avatar. Run `cargo hyuskui diff` to see changes."
      />
      <HAlert title="Build failed" description="The GPU process exited unexpectedly." variant="destructive" />
    </div>
  );
}

function CheckboxDemo() {
  const [checked, setChecked] = useState(true);
  return <HCheckbox checked={checked} onChange={setChecked} label="Accept terms and conditions" />;
}

function SwitchDemo() {
  const [on, setOn] = useState(false);
  return <HSwitch on={on} onChange={setOn} label="Airplane mode" />;
}

function TabsDemo() {
  const [tab, setTab] = useState(0);
  const panels = [
    "Make changes to your account here.",
    "Change your password here.",
    "Manage your plan and invoices.",
  ];
  return (
    <div className="flex flex-col gap-4">
      <HTabs tabs={["Account", "Password", "Billing"]} selected={tab} onSelect={setTab} />
      <p className="text-sm">{panels[tab]}</p>
    </div>
  );
}

function AvatarDemo() {
  return (
    <div className="flex items-center gap-3">
      <HAvatar initials="HK" src="https://github.com/hyuskui.png" />
      <HAvatar initials="ZD" />
      <HAvatar initials="RS" size={40} />
    </div>
  );
}

function SeparatorDemo() {
  return (
    <div className="flex w-[280px] flex-col gap-3">
      <div className="text-sm">hyuskui</div>
      <HSeparator />
      <div className="flex h-5 gap-3 text-sm">
        Docs
        <HSeparator vertical />
        Components
        <HSeparator vertical />
        GitHub
      </div>
    </div>
  );
}

function KbdDemo() {
  return (
    <div className="flex items-center gap-1 text-sm">
      Open the command palette with <HKbd>⌘</HKbd>
      <HKbd>K</HKbd>
    </div>
  );
}

export const demos: Record<string, React.ComponentType> = {
  button: ButtonDemo,
  badge: BadgeDemo,
  card: CardDemo,
  alert: AlertDemo,
  checkbox: CheckboxDemo,
  switch: SwitchDemo,
  tabs: TabsDemo,
  avatar: AvatarDemo,
  separator: SeparatorDemo,
  kbd: KbdDemo,
};

export function Demo({ name }: { name: string }) {
  const Component = demos[name];
  return Component ? <Component /> : null;
}
