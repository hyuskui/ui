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
} from "@/components/previews/primitives";

/** A small "app window" assembled from hyuskui replicas for the landing page. */
export function Showcase() {
  const [tab, setTab] = useState(0);
  const [notify, setNotify] = useState(true);
  const [sync, setSync] = useState(false);
  const [terms, setTerms] = useState(true);

  return (
    <div className="grid gap-4 md:grid-cols-3">
      <HCard
        className="md:col-span-2"
        title="Project settings"
        description="Changes apply to every window on next launch."
      >
        <div className="flex flex-col gap-5">
          <HTabs tabs={["General", "Rendering", "Updates"]} selected={tab} onSelect={setTab} />
          <div className="flex flex-col gap-4">
            <HSwitch on={notify} onChange={setNotify} label="Show build notifications" />
            <HSwitch on={sync} onChange={setSync} label="Sync settings across devices" />
            <HCheckbox checked={terms} onChange={setTerms} label="Send anonymous crash reports" />
          </div>
          <HSeparator />
          <div className="flex items-center justify-between gap-3">
            <div className="flex items-center gap-1 text-sm text-muted-foreground">
              Command palette <HKbd>⌘</HKbd>
              <HKbd>K</HKbd>
            </div>
            <div className="flex gap-2">
              <HButton variant="ghost" size="sm">
                Reset
              </HButton>
              <HButton size="sm">Save</HButton>
            </div>
          </div>
        </div>
      </HCard>

      <div className="flex flex-col gap-4">
        <HCard title="Team" description="3 people can edit.">
          <div className="flex flex-col gap-3">
            {[
              ["HK", "Hyusk", "Owner"],
              ["ZD", "Zed", "Editor"],
              ["RS", "Ferris", "Viewer"],
            ].map(([initials, name, role]) => (
              <div key={name} className="flex items-center gap-3 text-sm">
                <HAvatar initials={initials} />
                <span className="flex-1 font-medium">{name}</span>
                <HBadge variant={role === "Owner" ? "default" : "secondary"}>{role}</HBadge>
              </div>
            ))}
          </div>
        </HCard>
        <HAlert title="GPU frame time: 2.1 ms" description="Rendering at 120 fps on Metal." />
        <div className="flex flex-wrap gap-2">
          <HButton variant="outline" size="sm">
            Outline
          </HButton>
          <HButton variant="secondary" size="sm">
            Secondary
          </HButton>
          <HButton variant="destructive" size="sm">
            Delete
          </HButton>
        </div>
      </div>
    </div>
  );
}
