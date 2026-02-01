import { QRCodeSVG } from "qrcode.react";
import { X, Smartphone, Wifi } from "lucide-react";
import { motion } from "framer-motion";
import { Button } from "../ui/button";
import { Dialog, DialogContent, DialogHeader, DialogTitle } from "../ui/dialog";

// Placeholder for now since we haven't installed qrcode.react yet
// We will just use a visual placeholder to avoid extra dependencies for V1 if preferred,
// or I can try to install it. The user said "do it", so I should probably make it look good.
// Let's install `qrcode.react`.

interface RemoteAccessModalProps {
  isOpen: boolean;
  onClose: () => void;
}

import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

export function RemoteAccessModal({ isOpen, onClose }: RemoteAccessModalProps) {
  const [localIp, setLocalIp] = useState<string>("Loading...");

  useEffect(() => {
    if (isOpen) {
      invoke("get_local_ip")
        .then((ip) => setLocalIp((ip as string) + ":3030"))
        .catch(() => setLocalIp("IP Not Found"));
    }
  }, [isOpen]);

  return (
    <Dialog open={isOpen} onOpenChange={onClose}>
      <DialogContent className="sm:max-w-md bg-card border-border">
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2 text-xl">
             <Smartphone className="w-5 h-5 text-primary" />
             Remote Control
          </DialogTitle>
        </DialogHeader>

        <div className="flex flex-col items-center justify-center p-6 space-y-6">
            <div className="relative group">
            <div className="absolute -inset-1 bg-gradient-to-r from-blue-600 to-indigo-600 rounded-lg blur opacity-40 group-hover:opacity-75 transition duration-1000 group-hover:duration-200"></div>
            <div className="relative bg-white p-4 rounded-lg">
               { localIp !== "Loading..." && localIp !== "IP Not Found" ? (
                   <QRCodeSVG
                        value={`http://${localIp}`}
                        size={180}
                        fgColor="#000000"
                        bgColor="#ffffff"
                        level="M"
                   />
               ) : (
                   <div className="w-[180px] h-[180px] flex items-center justify-center text-muted-foreground">
                       {localIp}
                   </div>
               )}
            </div>
          </div>

          <div className="text-center space-y-2">
             <h3 className="text-sm font-medium text-muted-foreground uppercase tracking-wider">Connect via WiFi</h3>
             <code className="block bg-muted p-2 rounded text-sm font-mono text-foreground border border-border">
               http://{localIp}
             </code>
             <p className="text-xs text-muted-foreground max-w-[260px] mx-auto opacity-75">
               Scan with your phone to manage ports from your couch.
             </p>
          </div>

          <div className="flex items-center gap-2 text-xs text-amber-500 bg-amber-500/10 px-3 py-1 rounded-full border border-amber-500/20">
            <Wifi size={12} />
            <span>Ensure devices are on the same network</span>
          </div>
        </div>
      </DialogContent>
    </Dialog>
  );
}
