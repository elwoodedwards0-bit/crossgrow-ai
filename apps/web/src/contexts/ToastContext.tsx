'use client';

import React, { createContext, useContext, ReactNode } from 'react';
import { useToast, ToastContainer, ToastMessage } from '@/components/Toast';

interface ToastContextType {
  toasts: ToastMessage[];
  success: (message: string, duration?: number) => void;
  error: (message: string, duration?: number) => void;
  warning: (message: string, duration?: number) => void;
  info: (message: string, duration?: number) => void;
  removeToast: (id: string) => void;
}

const ToastContext = createContext<ToastContextType | undefined>(undefined);

export function ToastProvider({ children }: { children: ReactNode }) {
  const toastHooks = useToast();

  return (
    <ToastContext.Provider value={toastHooks}>
      {children}
      <ToastContainer toasts={toastHooks.toasts} removeToast={toastHooks.removeToast} />
    </ToastContext.Provider>
  );
}

export function useToastContext() {
  const context = useContext(ToastContext);
  if (context === undefined) {
    throw new Error('useToastContext must be used within a ToastProvider');
  }
  return context;
}

// 使用 useToastContext，不再导出 useToast 别名以避免命名冲突
