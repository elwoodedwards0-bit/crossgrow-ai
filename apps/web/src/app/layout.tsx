import type { Metadata } from "next";
import "./globals.css";
import Link from 'next/link';
import { ToastProvider } from '@/contexts/ToastContext';
import { AuthProvider } from '@/contexts/AuthContext';
import { AuthButton } from '@/components/AuthButton';

export const metadata: Metadata = {
  title: "CrossGrow AI",
  description: "AI电商内容生成平台 - 智能化的产品内容创作工具",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html
      lang="zh-CN"
      className="antialiased"
    >
      <body className="min-h-screen flex flex-col bg-gradient-to-br from-slate-50 via-white to-slate-100">
        <AuthProvider>
          <ToastProvider>
            {/* 导航栏 */}
            <nav className="sticky top-0 z-50 bg-white/80 backdrop-blur-xl border-b border-slate-200/50">
              <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div className="flex justify-between items-center h-16">
                  {/* Logo */}
                  <Link href="/" className="flex items-center gap-2 group">
                    <div className="w-8 h-8 rounded-lg bg-gradient-to-br from-violet-600 to-cyan-500 flex items-center justify-center text-white font-bold text-sm shadow-lg shadow-violet-500/30 group-hover:shadow-violet-500/50 transition-shadow">
                      C
                    </div>
                    <span className="text-xl font-bold bg-gradient-to-r from-slate-900 to-slate-700 bg-clip-text text-transparent">
                      CrossGrow
                    </span>
                  </Link>

                  {/* 导航链接 */}
                  <div className="hidden md:flex items-center gap-1">
                    <Link href="/" className="px-4 py-2 text-sm font-medium text-slate-600 hover:text-violet-600 hover:bg-violet-50 rounded-lg transition-all">
                      首页
                    </Link>
                    <Link href="/products" className="px-4 py-2 text-sm font-medium text-slate-600 hover:text-violet-600 hover:bg-violet-50 rounded-lg transition-all">
                      产品
                    </Link>
                    <Link href="/generate" className="px-4 py-2 text-sm font-medium text-slate-600 hover:text-violet-600 hover:bg-violet-50 rounded-lg transition-all">
                      生成
                    </Link>
                  </div>

                  {/* 登录/用户按钮 */}
                  <AuthButton />
                </div>
              </div>
            </nav>

            {/* 主内容 */}
            <main className="flex-1">
              {children}
            </main>

            {/* 页脚 */}
            <footer className="bg-white border-t border-slate-200/50 mt-auto">
              <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
                <div className="flex flex-col md:flex-row justify-between items-center gap-4">
                  <div className="flex items-center gap-2">
                    <div className="w-6 h-6 rounded-md bg-gradient-to-br from-violet-600 to-cyan-500 flex items-center justify-center text-white font-bold text-xs">
                      C
                    </div>
                    <span className="text-slate-600 font-medium">CrossGrow AI</span>
                  </div>
                  <p className="text-slate-500 text-sm">
                    © 2024 CrossGrow AI. All rights reserved.
                  </p>
                </div>
              </div>
            </footer>
          </ToastProvider>
        </AuthProvider>
      </body>
    </html>
  );
}
