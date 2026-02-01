import { Skull, AlertTriangle } from "lucide-react";

interface ConfirmKillModalProps {
  processName: string;
  pid: number;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmKillModal({
  processName,
  pid,
  onConfirm,
  onCancel,
}: ConfirmKillModalProps) {
  return (
    <div className="modal-overlay" onClick={onCancel}>
      <div className="modal confirm-modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h2 className="modal-title">
            <AlertTriangle size={20} color="var(--accent-red)" />
            Confirm Kill Process
          </h2>
        </div>
        <div className="modal-content">
          <p>Are you sure you want to kill this process?</p>
          <div className="confirm-details">
            <div>
              <strong>Process:</strong> {processName}
            </div>
            <div>
              <strong>PID:</strong> {pid}
            </div>
          </div>
          <p className="confirm-warning">
            This action cannot be undone. The process will be forcefully
            terminated.
          </p>
        </div>
        <div className="modal-actions">
          <button className="btn-secondary" onClick={onCancel}>
            Cancel
          </button>
          <button className="btn-danger" onClick={onConfirm}>
            <Skull size={16} />
            Kill Process
          </button>
        </div>
      </div>
    </div>
  );
}
