import { forwardRef } from "react";
import { GripVertical } from "lucide-react";
import {
  Panel,
  PanelGroup,
  PanelResizeHandle,
  type ImperativePanelHandle,
  type PanelGroupProps,
  type PanelProps,
  type PanelResizeHandleProps,
} from "react-resizable-panels";

export function ResizablePanelGroup({
  className = "",
  ...props
}: PanelGroupProps) {
  return (
    <PanelGroup className={`q-resizable-group ${className}`.trim()} {...props} />
  );
}

export const ResizablePanel = forwardRef<ImperativePanelHandle, PanelProps>(
  function ResizablePanel({ className = "", ...props }, ref) {
    return (
      <Panel
        ref={ref}
        className={`q-resizable-panel ${className}`.trim()}
        {...props}
      />
    );
  }
);

interface ResizableHandleProps extends PanelResizeHandleProps {
  withHandle?: boolean;
}

export function ResizableHandle({
  withHandle = false,
  className = "",
  ...props
}: ResizableHandleProps) {
  return (
    <PanelResizeHandle
      className={`q-resize-handle ${className}`.trim()}
      {...props}
    >
      {withHandle && (
        <div className="q-resize-grip" aria-hidden="true">
          <GripVertical size={11} strokeWidth={1.7} />
        </div>
      )}
    </PanelResizeHandle>
  );
}
