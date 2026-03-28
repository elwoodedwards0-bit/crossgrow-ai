'use client';

import Link from 'next/link';
import { LogOut, User } from 'lucide-react';
import { useAuth } from '@/contexts/AuthContext';

export function AuthButton() {
  const { user, isAuthenticated, logout } = useAuth();

  if (isAuthenticated) {
    return (
      <div className="flex items-center gap-3">
        <div className="flex items-center gap-2 text-sm text-slate-600">
          <User className="w-4 h-4" />
          <span>{user?.email}</span>
        </div>
        <button 
          onClick={logout}
          className="flex items-center gap-1 px-3 py-2 text-sm font-medium text-slate-600 hover:text-red-600 hover:bg-red-50 rounded-lg transition-all"
        >
          <LogOut className="w-4 h-4" />
          退出
        </button>
      </div>
    );
  }
  
  return (
    <Link href="/login" className="btn shadow-lg shadow-violet-500/30 hover:shadow-violet-500/50">
      登录
    </Link>
  );
}