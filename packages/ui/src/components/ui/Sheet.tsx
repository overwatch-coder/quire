import * as DialogPrimitive from "@radix-ui/react-dialog";
import { X } from "lucide-react";
import type { ComponentPropsWithoutRef, ReactNode } from "react";

export const Sheet = DialogPrimitive.Root;
export const SheetTrigger = DialogPrimitive.Trigger;
export const SheetClose = DialogPrimitive.Close;

interface SheetContentProps
  extends ComponentPropsWithoutRef<typeof DialogPrimitive.Content> {
  side?: "left" | "right";
}

export function SheetContent({
  side = "right",
  className = "",
  children,
  ...props
}: SheetContentProps) {
  return (
    <DialogPrimitive.Portal>
      <DialogPrimitive.Overlay className="q-sheet-overlay" />
      <DialogPrimitive.Content
        className={`q-sheet-content q-sheet-${side} ${className}`.trim()}
        {...props}
      >
        {children}
        <DialogPrimitive.Close className="q-dialog-close" aria-label="Close">
          <X size={15} strokeWidth={1.7} />
        </DialogPrimitive.Close>
      </DialogPrimitive.Content>
    </DialogPrimitive.Portal>
  );
}

export function SheetHeader({ children }: { children: ReactNode }) {
  return <div className="q-sheet-header">{children}</div>;
}

export function SheetTitle({
  className = "",
  ...props
}: ComponentPropsWithoutRef<typeof DialogPrimitive.Title>) {
  return (
    <DialogPrimitive.Title className={`q-dialog-title ${className}`.trim()} {...props} />
  );
}

export function SheetDescription({
  className = "",
  ...props
}: ComponentPropsWithoutRef<typeof DialogPrimitive.Description>) {
  return (
    <DialogPrimitive.Description
      className={`q-dialog-desc ${className}`.trim()}
      {...props}
    />
  );
}
