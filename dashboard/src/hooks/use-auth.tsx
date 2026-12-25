import React, { createContext, useContext, useEffect, useState } from "react"
import { useLocation, Navigate } from "react-router-dom"
import { useQueryClient } from "@tanstack/react-query"
import { fetchStatus, setAuthToken } from "@/lib/api"

type AuthContextType = {
    apiKey: string | null
    setApiKey: (key: string | null) => void
    isAuthenticated: boolean
    /** Still finding out whether this server needs a key. */
    isChecking: boolean
}

const AuthContext = createContext<AuthContextType>(null!)

export function AuthProvider({ children }: { children: React.ReactNode }) {
    const queryClient = useQueryClient()
    const [apiKey, setApiKeyState] = useState<string | null>(
        localStorage.getItem("hyperspace_api_key")
    )
    const [isOpen, setIsOpen] = useState(false)
    const [isChecking, setIsChecking] = useState(!apiKey)

    // A server without keys (loopback only) accepts requests as they are.
    useEffect(() => {
        if (apiKey) return
        fetchStatus()
            .then(() => setIsOpen(true))
            .catch(() => setIsOpen(false))
            .finally(() => setIsChecking(false))
    }, [apiKey])

    const setApiKey = (key: string | null) => {
        if (key) {
            localStorage.setItem("hyperspace_api_key", key)
        } else {
            localStorage.removeItem("hyperspace_api_key")
        }
        setAuthToken(key ?? "")
        // Nothing of one user may stay on the screen of the next.
        queryClient.clear()
        setApiKeyState(key)
    }

    return (
        <AuthContext.Provider
            value={{ apiKey, setApiKey, isAuthenticated: !!apiKey || isOpen, isChecking }}
        >
            {children}
        </AuthContext.Provider>
    )
}

export function useAuth() {
    return useContext(AuthContext)
}

export function RequireAuth({ children }: { children: React.ReactElement }) {
    const auth = useAuth()
    const location = useLocation()

    if (auth.isChecking) return null
    if (!auth.isAuthenticated) {
        return <Navigate to="/login" state={{ from: location }} replace />
    }

    return children
}
