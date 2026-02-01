import { useMemo } from "react";
import { PortInfo } from "../../types";
import { motion } from "framer-motion";

interface NetworkGraphProps {
    ports: PortInfo[];
}

export function NetworkGraph({ ports }: NetworkGraphProps) {
    // Group processes by type or parent to create a simple visual clustering
    // For V1 Without a heavy graph lib, we will use a "Galaxy" layout
    // Center = System/Kernel (Abstract)
    // Orbits = Process Types

    // V2: Force-Directed Tree Layout
    // We link nodes based on Parent PID -> One-way force
    const nodes = useMemo(() => {
        const centerX = 400;
        const centerY = 250;

        // Map PIDs to objects for easy lookup
        const nodeMap = new Map(ports.map(p => [p.pid, { ...p, x: centerX, y: centerY, vx: 0, vy: 0 }]));
        const linkMap: { source: number, target: number }[] = [];

        // Identify links
        ports.forEach(p => {
            if (p.parent_pid && nodeMap.has(p.parent_pid)) {
                linkMap.push({ source: p.parent_pid, target: p.pid });
            }
        });

        // Mock Layout for V2 (Visuals > Exact Match for now)
        return Array.from(nodeMap.values()).map((node, i) => {
             // If it has a parent in the set, it's a child node -> push outward
             const hasParent = node.parent_pid && nodeMap.has(node.parent_pid);
             // const isParent = linkMap.some(l => l.source === node.pid);

             const baseRadius = hasParent ? 180 : 80;
             const angle = (i / ports.length) * 2 * Math.PI; // Distribute evenly

             // Dynamic X/Y
             const x = centerX + Math.cos(angle) * baseRadius + (Math.random() * 40 - 20);
             const y = centerY + Math.sin(angle) * baseRadius + (Math.random() * 40 - 20);

             return { ...node, x, y };
        });
    }, [ports]);

    // Re-calculate links based on new positions for SVG lines
    const links = useMemo(() => {
        const activeLinks: { x1: number, y1: number, x2: number, y2: number, id: string }[] = [];
        const nodeLookup = new Map(nodes.map(n => [n.pid, n]));

        nodes.forEach(node => {
            if (node.parent_pid && nodeLookup.has(node.parent_pid)) {
                const parent = nodeLookup.get(node.parent_pid)!;
                activeLinks.push({
                    x1: parent.x,
                    y1: parent.y,
                    x2: node.x,
                    y2: node.y,
                    id: `${parent.pid}-${node.pid}`
                });
            }
        });
        return activeLinks;
    }, [nodes]);

    return (
        <div className="w-full h-[500px] bg-black/20 rounded-xl border border-border/50 relative overflow-hidden group">
            <div className="absolute inset-0 flex items-center justify-center pointer-events-none opacity-20">
                 <div className="w-[300px] h-[300px] border border-primary/20 rounded-full animate-spin-slow" />
                 <div className="absolute w-[500px] h-[500px] border border-primary/10 rounded-full animate-reverse-spin" />
            </div>

            <svg className="w-full h-full">
                {/* Real Parent-Child Edges */}
                {links.map(link => (
                    <line
                        key={link.id}
                        x1={link.x1} y1={link.y1}
                        x2={link.x2} y2={link.y2}
                        stroke="rgba(100, 116, 139, 0.4)" // Slate-500 optimized
                        strokeWidth="2"
                        strokeDasharray="4"
                    />
                ))}

                {/* Nodes */}
                {nodes.map(node => (
                    <g key={node.pid}>
                        <foreignObject x={node.x - 20} y={node.y - 20} width={40} height={40}>
                            <motion.div
                                initial={{ scale: 0 }}
                                animate={{ scale: 1 }}
                                whileHover={{ scale: 1.5, zIndex: 10 }}
                                className={`w-10 h-10 rounded-full flex items-center justify-center text-[10px] font-bold border-2 shadow-lg cursor-pointer transition-colors
                                    ${node.is_dangerous
                                        ? "bg-destructive/20 border-destructive text-destructive shadow-destructive/20"
                                        : "bg-primary/20 border-primary text-primary shadow-primary/20"
                                    }
                                `}
                                title={`${node.process_name} (PID: ${node.pid})`}
                            >
                                {node.port}
                            </motion.div>
                        </foreignObject>
                    </g>
                ))}
            </svg>

            <div className="absolute bottom-4 right-4 bg-background/80 backdrop-blur p-2 rounded border border-border text-xs">
                Visualizing {ports.length} Active Processes
            </div>
        </div>
    );
}
