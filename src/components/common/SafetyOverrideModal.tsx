import { motion } from "framer-motion";
import { AlertCircle, ShieldAlert } from "lucide-react";

interface SafetyOverrideModalProps {
  processName: string;
  port: number;
  reason?: string;
  onOverride: () => void;
  onCancel: () => void;
}

export function SafetyOverrideModal({
  processName,
  port,
  reason = "This port is on the whitelist.",
  onOverride,
  onCancel,
}: SafetyOverrideModalProps) {
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50 backdrop-blur-sm">
      <motion.div
        initial={{ opacity: 0, scale: 0.95 }}
        animate={{ opacity: 1, scale: 1 }}
        exit={{ opacity: 0, scale: 0.95 }}
        className="relative w-full max-w-md p-6 bg-card border border-destructive/50 rounded-lg shadow-xl"
      >
        <div className="flex flex-col items-center text-center space-y-4">
          <div className="p-3 bg-destructive/10 rounded-full text-destructive">
            <ShieldAlert size={32} />
          </div>

          <h3 className="text-xl font-bold text-foreground">Action Blocked</h3>

          <div className="text-muted-foreground">
            <p>You are trying to kill <strong className="text-foreground">{processName}</strong> on Port <code className="bg-muted px-1 rounded">{port}</code>.</p>
            <p className="mt-2 text-sm text-destructive font-medium bg-destructive/5 p-2 rounded">
                Reason: {reason}
            </p>
          </div>

          <div className="p-4 w-full bg-secondary/50 rounded-md text-left text-xs text-muted-foreground">
            <div className="flex items-start gap-2">
                <AlertCircle size={14} className="mt-0.5" />
                <span>
                    Killing this process might cause system instability or data loss if it is critical.
                </span>
            </div>
          </div>

          <div className="flex gap-3 w-full mt-4">
            <button
              onClick={onCancel}
              className="flex-1 px-4 py-2 text-sm font-medium bg-secondary hover:bg-secondary/80 rounded-md transition-colors"
            >
              Cancel
            </button>
            <button
              onClick={onOverride}
              className="flex-1 px-4 py-2 text-sm font-medium bg-destructive hover:bg-destructive/90 text-destructive-foreground rounded-md transition-colors"
            >
              Unprotect & Kill
            </button>
          </div>
        </div>
      </motion.div>
    </div>
  );
}
