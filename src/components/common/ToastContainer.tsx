import { X, CheckCircle, XCircle, AlertCircle, Info } from "lucide-react";
import type { Toast as ToastType } from "../../hooks/useToast";

interface ToastContainerProps {
  toasts: ToastType[];
  onRemove: (id: number) => void;
}

export function ToastContainer({ toasts, onRemove }: ToastContainerProps) {
  return (
    <div className="toast-container">
      {toasts.map((toast) => (
        <div key={toast.id} className={`toast ${toast.type}`}>
          {toast.type === "success" && (
            <CheckCircle className="toast-icon success" />
          )}
          {toast.type === "error" && <XCircle className="toast-icon error" />}
          {toast.type === "warning" && (
            <AlertCircle className="toast-icon warning" />
          )}
          {toast.type === "info" && <Info className="toast-icon info" />}
          <div className="toast-content">
            <div className="toast-title">{toast.title}</div>
            <div className="toast-message">{toast.message}</div>
          </div>
          <button className="toast-close" onClick={() => onRemove(toast.id)}>
            <X size={14} />
          </button>
        </div>
      ))}
    </div>
  );
}
