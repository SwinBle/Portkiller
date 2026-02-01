import { motion, AnimatePresence } from "framer-motion";
import {
  ChevronUp,
  ChevronDown,
  Star,
  Eye,
  Skull,
  ShieldCheck
} from "lucide-react";
import type { PortInfo } from "../../types";
import { getTypeIcon } from "../../utils/portUtils";
import { cn } from "../../lib/utils";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "../ui/tooltip";
import { useTranslation } from "../../i18n/LanguageContext";

type SortColumn = "port" | "process" | "pid" | "type" | "danger";
type SortDirection = "asc" | "desc";

interface PortTableProps {
  ports: PortInfo[];
  loading: boolean;
  selectedPort: PortInfo | null;
  sortBy: SortColumn;
  sortDir: SortDirection;
  favorites: number[];
  watched: number[];
  whitelist: number[];
  search: string;
  category: string;

  onPortSelect: (port: PortInfo) => void;
  onSort: (column: SortColumn) => void;
  onToggleFavorite: (port: number) => void;
  onToggleWatched: (port: number) => void;
  onToggleWhitelist: (port: number) => void;
  onKillProcess: (pid: number, processName: string) => void;
}

export function PortTable({
  ports,
  loading,
  selectedPort,
  sortBy,
  sortDir,
  favorites,
  watched,
  whitelist,
  search,
  category,
  onPortSelect,
  onSort,
  onToggleFavorite,
  onToggleWatched,
  onKillProcess,
}: PortTableProps) {
  if (loading) {
    return (
      <div className="flex-1 flex items-center justify-center">
        <div className="flex flex-col items-center gap-4">
          <div className="w-12 h-12 border-4 border-muted border-t-primary animate-spin" />
          <span className="text-primary font-bold tracking-widest text-sm">SCANNING_system...</span>
        </div>
      </div>
    );
  }

  if (ports.length === 0) {
    return (
      <div className="flex-1 flex flex-col items-center justify-center text-muted-foreground font-mono">
        <div className="text-6xl mb-6 opacity-20 font-bold">404</div>
        <h3 className="text-xl font-bold text-foreground mb-2">NO_PORTS_FOUND</h3>
        <p className="text-sm">
          {search
            ? "ADJUST_SEARCH_QUERY"
            : category === "dangerous"
            ? "SYSTEM_SECURE"
            : "NO_ACTIVE_LISTENERS"}
        </p>
      </div>
    );
  }

  const SortIcon = ({ column }: { column: SortColumn }) => {
    if (sortBy !== column) return null;
    return sortDir === "asc" ? <ChevronUp size={12} /> : <ChevronDown size={12} />;
  };

  const HeaderCell = ({ column, label, className }: { column: SortColumn; label: string; className?: string }) => (
    <th
      className={cn(
        "px-6 py-4 text-left text-xs font-bold text-muted-foreground uppercase tracking-widest cursor-pointer hover:text-primary transition-colors select-none",
        className
      )}
      onClick={() => onSort(column)}
    >
      <div className="flex items-center gap-2">
        {label}
        <SortIcon column={column} />
      </div>
    </th>
  );

  const { t } = useTranslation();

  return (
    <div className="flex-1 overflow-auto bg-background">
      <table className="w-full border-collapse">
        <thead className="sticky top-0 bg-background border-b-2 border-border z-10">
          <tr>
            <HeaderCell column="danger" label={t("table.status")} className="w-20" />
            <HeaderCell column="port" label={t("table.port")} className="w-28" />
            <HeaderCell column="process" label={t("table.process")} />
            <HeaderCell column="pid" label={t("table.pid")} className="w-24" />
            <HeaderCell column="type" label={t("table.type")} className="w-32" />
            <th className="px-6 py-4 text-left text-xs font-bold text-muted-foreground uppercase tracking-widest w-24">Resources</th>
            <th className="px-6 py-4 text-left text-xs font-bold text-muted-foreground uppercase tracking-widest">Address</th>
            <th className="px-6 py-4 text-right text-xs font-bold text-muted-foreground uppercase tracking-widest w-40">CMD</th>
          </tr>
        </thead>
        <tbody className="divide-y divide-border font-mono text-sm">
          <AnimatePresence mode="popLayout">
            {ports.map((port) => {
              const TypeIcon = getTypeIcon(port.process_type);
              const isSelected = selectedPort?.port === port.port;
              const isFavorite = favorites.includes(port.port);
              const isWatched = watched.includes(port.port);
              const isWhitelisted = whitelist.includes(port.port);
              const isProtected = port.is_protected || isWhitelisted;

              return (
                <motion.tr
                  key={port.port}
                  layout
                  initial={{ opacity: 0, x: -20 }}
                  animate={{ opacity: 1, x: 0 }}
                  exit={{
                    opacity: 0,
                    x: -50,
                    scaleX: 1.5,
                    filter: "blur(10px) brightness(2)",
                    backgroundColor: "var(--color-destructive)",
                    transition: { duration: 0.4, ease: "easeIn" }
                  }}
                  onClick={() => onPortSelect(port)}
                  className={cn(
                    "group cursor-pointer transition-all duration-150",
                    isSelected
                        ? "bg-primary text-primary-foreground border-primary"
                        : "hover:bg-muted hover:text-foreground"
                  )}
                >
                  {/* Status */}
                  <td className="px-6 py-4">
                    <div className={cn(
                        "w-3 h-3 border-2 transition-colors",
                         port.danger_level === 3 ? "bg-destructive border-destructive" :
                         port.danger_level === 2 ? "bg-warning border-warning" :
                         isSelected ? "bg-white border-white" : "bg-transparent border-muted-foreground",
                         // If selected, the dot might need to change color to be visible against green background
                         isSelected && port.danger_level === 0 && "bg-primary-foreground border-primary-foreground"
                      )}
                    />
                  </td>

                  {/* Port */}
                  <td className="px-6 py-4">
                    <div className="flex items-center gap-2">
                        <span className="font-bold">{port.port}</span>
                        {isProtected && <ShieldCheck size={12} className={cn(isSelected ? "text-primary-foreground" : "text-success")} />}
                    </div>
                  </td>

                  {/* Process */}
                  <td className="px-6 py-4">
                    <div className="flex items-center gap-3">
                      <TypeIcon size={14} className={cn("opacity-70", isSelected && "text-primary-foreground")} />
                      <span className="font-medium">{port.process_name}</span>
                    </div>
                  </td>

                  {/* PID */}
                  <td className="px-6 py-4 text-xs opacity-80">
                    {port.pid}
                  </td>

                  {/* Type */}
                  <td className="px-6 py-4">
                    <span className={cn(
                        "text-[10px] uppercase border px-1.5 py-0.5 font-bold tracking-wider",
                        isSelected ? "border-primary-foreground text-primary-foreground" : "border-border text-muted-foreground"
                    )}>
                      {port.process_type}
                    </span>
                  </td>

                  {/* CPU & Memory */}
                  <td className="px-6 py-4 text-xs font-mono">
                    <div className="flex flex-col gap-0.5">
                      {port.cpu_usage !== undefined && port.cpu_usage !== null && (
                        <span className={cn(port.cpu_usage > 10 ? "text-warning" : "opacity-70")}>
                          {port.cpu_usage.toFixed(1)}% CPU
                        </span>
                      )}
                      {port.memory_usage && (
                        <span className="opacity-50 text-[10px]">
                          {port.memory_usage}
                        </span>
                      )}
                    </div>
                  </td>

                  {/* Address */}
                  <td className="px-6 py-4 text-xs opacity-70">
                    {port.address}
                  </td>

                  {/* Actions */}
                  <td className="px-6 py-4">
                    <div className="flex items-center justify-end gap-2 opacity-0 group-hover:opacity-100 transition-opacity">
                      <TooltipProvider delayDuration={300}>
                        <Tooltip>
                          <TooltipTrigger asChild>
                            <button
                              className={cn(
                                  "w-8 h-8 flex items-center justify-center transition-colors border border-transparent hover:border-current",
                                  isFavorite && "text-yellow-500",
                                  isSelected && "hover:bg-white/20"
                              )}
                              onClick={(e) => { e.stopPropagation(); onToggleFavorite(port.port); }}
                            >
                              <Star size={14} className={cn(isFavorite && "fill-current")} />
                            </button>
                          </TooltipTrigger>
                          <TooltipContent>Favorite</TooltipContent>
                        </Tooltip>

                        <Tooltip>
                          <TooltipTrigger asChild>
                            <button
                              className={cn(
                                  "w-8 h-8 flex items-center justify-center transition-colors border border-transparent hover:border-current",
                                  isWatched && "text-info",
                                  isSelected && "hover:bg-white/20"
                              )}
                              onClick={(e) => { e.stopPropagation(); onToggleWatched(port.port); }}
                            >
                              <Eye size={14} />
                            </button>
                          </TooltipTrigger>
                          <TooltipContent>Watch</TooltipContent>
                        </Tooltip>

                        {!isProtected && (
                          <Tooltip>
                            <TooltipTrigger asChild>
                              <button
                                className={cn(
                                    "w-8 h-8 flex items-center justify-center transition-colors border border-transparent hover:border-destructive hover:bg-destructive hover:text-white",
                                    isSelected && "hover:bg-white hover:text-destructive"
                                )}
                                onClick={(e) => { e.stopPropagation(); onKillProcess(port.pid, port.process_name); }}
                              >
                                <Skull size={14} />
                              </button>
                            </TooltipTrigger>
                            <TooltipContent>Kill Process</TooltipContent>
                          </Tooltip>
                        )}
                      </TooltipProvider>
                    </div>
                  </td>
                </motion.tr>
              );
            })}
          </AnimatePresence>
        </tbody>
      </table>
    </div>
  );
}
