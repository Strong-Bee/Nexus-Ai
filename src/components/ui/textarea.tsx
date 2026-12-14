// Textarea with auto-resize for the composer.
import * as React from "react";
import { cn } from "../../lib/utils";

export interface TextareaProps
  extends React.TextareaHTMLAttributes<HTMLTextAreaElement> {}

export const Textarea = React.forwardRef<HTMLTextAreaElement, TextareaProps>(
  ({ className, ...props }, ref) => (
    <textarea
      ref={ref}
      className={cn(
        "w-full resize-none bg-transparent text-sm text-foreground placeholder:text-muted outline-none min-h-[24px] max-h-[200px]",
        className
      )}
      {...props}
    />
  )
);
Textarea.displayName = "Textarea";

// Auto-resizing textarea.
export function AutoResizeTextarea(props: TextareaProps) {
  const ref = React.useRef<HTMLTextAreaElement>(null);
  const { onChange, ...rest } = props;

  React.useEffect(() => {
    const el = ref.current;
    if (!el) return;
    el.style.height = "0px";
    el.style.height = `${el.scrollHeight}px`;
  }, [props.value]);

  return (
    <Textarea
      {...rest}
      ref={ref}
      onChange={(e) => {
        const el = e.currentTarget;
        el.style.height = "0px";
        el.style.height = `${el.scrollHeight}px`;
        onChange?.(e);
      }}
    />
  );
}