import React from 'react'
import ReactDOM from 'react-dom/client'
import { BrowserRouter } from 'react-router-dom'
import { MutationCache, QueryClient, QueryClientProvider } from '@tanstack/react-query'
import App from './App.tsx'
import { Dialogs } from './components/Dialogs'
import { errorText } from './lib/api'
import { notify } from './lib/dialogs'
import './index.css'

const queryClient = new QueryClient({
  mutationCache: new MutationCache({
    // Forms that show the error next to the fields set `meta.inline`.
    onError: (e, _variables, _context, mutation) => {
      if (!mutation.options.onError && !mutation.meta?.inline) notify('Failed: ' + errorText(e))
    },
  }),
})

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <QueryClientProvider client={queryClient}>
      <BrowserRouter>
        <App />
        <Dialogs />
      </BrowserRouter>
    </QueryClientProvider>
  </React.StrictMode>,
)
