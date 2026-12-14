// Reusable settings control rows bound to the settings store.
import type { ReactNode } from "react";
import { useSettingsStore } from "../../stores/settingsStore";
import { Input } from "../../components/ui/input";
import { Select } from "../../components/ui/select";
import { Toggle } from "../../components/ui/toggle";
import { cn } from "../../lib/utils";

export function SettingRow({
  label,
  description,
  children,
  htmlFor,
  danger,
}: {
  label: string;
  description?: string;
  children: ReactNode;
  htmlFor?: string;
  danger?: boolean;
}) {
  return (
    <div className="flex items-start justify-between gap-6 py-3.5">
      <div className="min-w-0 flex-1">
        <label
          htmlFor={htmlFor}
          className={cn("block text-sm font-medium", danger ? "text-destructive" : "text-foreground")}
        >
          {label}
        </label>
        {description && (
          <p className="mt-0.5 text-xs leading-relaxed text-muted-foreground">{description}</p>
        )}
      </div>
      <div className="flex w-[300px] shrink-0 items-center justify-end gap-2">{children}</div>
    </div>
  );
}

export function TextSetting({
  settingKey,
  label,
  description,
  placeholder,
  type = "text",
}: {
  settingKey: string;
  label: string;
  description?: string;
  placeholder?: string;
  type?: string;
}) {
  const value = useSettingsStore((s) => s.values[settingKey] ?? "");
  const set = useSettingsStore((s) => s.set);
  const id = `setting-${settingKey}`;
  return (
    <SettingRow label={label} description={description} htmlFor={id}>
      <Input
        id={id}
        type={type}
        value={value}
        placeholder={placeholder}
        onChange={(e) => set(settingKey, e.target.value)}
      />
    </SettingRow>
  );
}

export function NumberSetting({
  settingKey,
  label,
  description,
  placeholder,
  min,
  max,
  step,
}: {
  settingKey: string;
  label: string;
  description?: string;
  placeholder?: string;
  min?: number;
  max?: number;
  step?: number;
}) {
  const value = useSettingsStore((s) => s.values[settingKey] ?? "");
  const set = useSettingsStore((s) => s.set);
  const id = `setting-${settingKey}`;
  return (
    <SettingRow label={label} description={description} htmlFor={id}>
      <Input
        id={id}
        type="number"
        value={value}
        placeholder={placeholder}
        min={min}
        max={max}
        step={step}
        onChange={(e) => set(settingKey, e.target.value)}
      />
    </SettingRow>
  );
}

export function SelectSetting({
  settingKey,
  label,
  description,
  options,
}: {
  settingKey: string;
  label: string;
  description?: string;
  options: { value: string; label: string }[];
}) {
  const value = useSettingsStore((s) => s.values[settingKey] ?? "");
  const set = useSettingsStore((s) => s.set);
  const id = `setting-${settingKey}`;
  return (
    <SettingRow label={label} description={description} htmlFor={id}>
      <Select id={id} value={value} onChange={(e) => set(settingKey, e.target.value)}>
        {options.map((o) => (
          <option key={o.value} value={o.value}>
            {o.label}
          </option>
        ))}
      </Select>
    </SettingRow>
  );
}

export function ToggleSetting({
  settingKey,
  label,
  description,
  defaultValue = "false",
}: {
  settingKey: string;
  label: string;
  description?: string;
  defaultValue?: string;
}) {
  const value = useSettingsStore((s) => s.values[settingKey] ?? defaultValue);
  const set = useSettingsStore((s) => s.set);
  return (
    <SettingRow label={label} description={description}>
      <Toggle checked={value === "true"} onChange={(v) => set(settingKey, String(v))} />
    </SettingRow>
  );
}

export function SectionCard({
  title,
  description,
  children,
}: {
  title: string;
  description?: string;
  children: ReactNode;
}) {
  return (
    <section className="rounded-xl border border-border bg-surface">
      <header className="border-b border-border px-5 py-3.5">
        <h2 className="text-sm font-semibold text-foreground">{title}</h2>
        {description && <p className="mt-0.5 text-xs text-muted-foreground">{description}</p>}
      </header>
      <div className="divide-y divide-border px-5">{children}</div>
    </section>
  );
}