import { Outlet, NavLink, useLocation } from "react-router-dom"
import { useState } from "react"
import { LayoutDashboard, Database, Search, Settings, Network, ArrowUpDown, Waves, Activity, Bot, Blocks, LogOut, Menu, Server } from "lucide-react"
import { cn } from "@/lib/utils"
import { useQuery } from "@tanstack/react-query"
import { fetchStatus, api } from "@/lib/api"
import { useAuth } from "@/hooks/use-auth"
import { Button } from "@/components/ui/button"

export function DashboardLayout() {
    const { data: status } = useQuery({
        queryKey: ['status'],
        queryFn: fetchStatus
    })
    const { apiKey, setApiKey } = useAuth()
    const { pathname } = useLocation()
    /** Page the menu was opened on: going to another one closes it. */
    const [menuPage, setMenuPage] = useState<string | null>(null)
    const menuOpen = menuPage === pathname
    const setMenuOpen = (open: boolean) => setMenuPage(open ? pathname : null)

    return (
        <div className="flex h-screen w-full bg-background text-foreground overflow-hidden">
            {/* Sidebar */}
            {menuOpen && (
                <div className="fixed inset-0 z-30 bg-black/60 md:hidden" onClick={() => setMenuOpen(false)} />
            )}
            <aside className={cn(
                "w-64 shrink-0 border-r bg-card flex-col md:static md:flex",
                menuOpen ? "fixed inset-y-0 left-0 z-40 flex" : "hidden"
            )}>
                <div className="p-6">
                    <div className="flex items-center gap-3">
                        <div className="h-8 w-8 flex items-center justify-center font-bold text-primary text-lg">
                            [H]
                        </div>
                        <span className="text-lg font-bold tracking-tight">HyperspaceDB</span>
                    </div>
                </div>

                <nav className="space-y-1 px-4 flex-1 overflow-y-auto">
                    <NavItem to="/" icon={LayoutDashboard} label="Overview" />
                    <NavItem to="/collections" icon={Database} label="Collections" />
                    <NavItem to="/nodes" icon={Server} label="Cluster Nodes" />
                    <NavItem to="/explorer" icon={Search} label="Data Explorer" />
                    <NavItem to="/graph" icon={Network} label="Graph Explorer" />
                    <NavItem to="/plugins" icon={Blocks} label="PDK Plugins" />
                    <NavItem to="/import-export" icon={ArrowUpDown} label="Import & Export" />
                    <NavItem to="/trajectory" icon={Waves} label="Trajectories" />
                    <NavItem to="/agent-skills" icon={Bot} label="Agent Skills" />
                    <NavItem to="/settings" icon={Settings} label="Settings" />
                </nav>

                <div className="p-4 border-t border-border/50">
                    <HealthIndicator />
                    <div className="text-xs text-muted-foreground mt-4">
                        <p>v{status?.version}</p>
                        {status?.user && (
                            <p className="truncate" title={status.user.id}>{status.user.id} · {status.user.role}</p>
                        )}
                    </div>
                    {apiKey && (
                        <Button variant="ghost" size="sm" className="mt-2 w-full justify-start px-2 text-muted-foreground" onClick={() => setApiKey(null)}>
                            <LogOut className="mr-2 h-4 w-4" /> Sign out
                        </Button>
                    )}
                </div>
            </aside>

            {/* Main Content */}
            <main className="flex-1 min-w-0 overflow-auto bg-background/50">
                <div className="flex items-center gap-2 border-b bg-card p-3 md:hidden">
                    <Button variant="ghost" size="icon" aria-label="Open menu" onClick={() => setMenuOpen(true)}>
                        <Menu className="h-5 w-5" />
                    </Button>
                    <span className="font-bold">HyperspaceDB</span>
                </div>
                <div className="w-full p-6 md:p-8">
                    <Outlet />
                </div>
            </main>
        </div>
    )
}

function NavItem({ to, icon: Icon, label, badge, disabled }: any) {
    if (disabled) {
        return (
            <div className="flex items-center gap-3 rounded-md px-3 py-2 text-sm font-medium text-muted-foreground/50 cursor-not-allowed">
                <Icon className="h-4 w-4" />
                <span>{label}</span>
                {badge && <span className="ml-auto text-[10px] border border-muted-foreground/30 px-1.5 rounded text-muted-foreground">{badge}</span>}
            </div>
        )
    }
    return (
        <NavLink
            to={to}
            className={({ isActive }) =>
                cn(
                    "flex items-center gap-3 rounded-md px-3 py-2 text-sm font-medium transition-colors hover:bg-accent hover:text-accent-foreground",
                    isActive ? "bg-accent text-accent-foreground" : "text-muted-foreground"
                )
            }
        >
            <Icon className="h-4 w-4" />
            <span>{label}</span>
            {badge && <span className="ml-auto text-[10px] bg-primary/10 text-primary px-1.5 py-0.5 rounded font-semibold">{badge}</span>}
        </NavLink>
    )
}
function HealthIndicator() {
    const { data, isError } = useQuery({
        queryKey: ['health'],
        queryFn: () => api.get("/health").then(r => r.data),
        refetchInterval: 10000,
    })

    const status = data?.status || (isError ? "OFFLINE" : "CONNECTING")
    const isOnline = status === "ONLINE"

    return (
        <div className="flex items-center gap-2 px-2 py-1.5 rounded bg-zinc-950/50 border border-white/5">
            <div className={cn(
                "h-2 w-2 rounded-full animate-pulse",
                isOnline ? "bg-green-500 shadow-[0_0_8px_rgba(34,197,94,0.6)]" : "bg-red-500 shadow-[0_0_8px_rgba(239,68,68,0.6)]"
            )} />
            <div className="flex flex-col">
                <span className="text-[10px] font-bold uppercase tracking-wider text-zinc-400">System Status</span>
                <span className={cn("text-xs font-medium", isOnline ? "text-green-400" : "text-red-400")}>
                    {status}
                </span>
            </div>
            <Activity className="ml-auto h-3 w-3 text-zinc-600" />
        </div>
    )
}
