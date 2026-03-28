'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import Link from 'next/link';
import { Sparkles, Zap, Globe, ArrowRight, Check, Star } from 'lucide-react';

export default function HomePage() {
  return (
    <div className="min-h-screen bg-white">
      {/* Hero Section */}
      <section className="relative pt-32 pb-20 lg:pt-40 lg:pb-32 overflow-hidden">
        <div className="absolute inset-0 bg-gradient-to-br from-violet-50 via-white to-cyan-50" />
        <div className="absolute top-1/4 left-1/4 w-96 h-96 bg-violet-200/30 rounded-full blur-3xl" />
        <div className="absolute bottom-1/4 right-1/4 w-96 h-96 bg-cyan-200/30 rounded-full blur-3xl" />
        
        <div className="relative max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
          <div className="text-center max-w-4xl mx-auto">
            <div className="inline-flex items-center gap-2 px-4 py-2 rounded-full bg-violet-100 border border-violet-200 mb-8">
              <Sparkles className="w-4 h-4 text-violet-600" />
              <span className="text-sm font-medium text-violet-700">AI驱动的电商内容生成平台</span>
            </div>

            <h1 className="text-5xl md:text-6xl lg:text-7xl font-bold text-slate-900 leading-tight mb-6">
              用AI重塑您的
              <span className="bg-gradient-to-r from-violet-600 to-cyan-500 bg-clip-text text-transparent"> 电商内容</span>
            </h1>

            <p className="text-xl text-slate-600 mb-10 max-w-2xl mx-auto leading-relaxed">
              一键生成高质量的产品图片、视频、文案和本地化内容。让AI成为您的内容创作助手，提升转化率，节省时间与成本。
            </p>

            <div className="flex flex-col sm:flex-row items-center justify-center gap-4">
              <Link href="/login" className="btn text-lg px-8 py-4 shadow-xl shadow-violet-500/30 w-full sm:w-auto">
                <Sparkles className="w-5 h-5" />
                免费开始使用
                <ArrowRight className="w-5 h-5" />
              </Link>
              <button className="px-8 py-4 text-slate-700 font-medium hover:text-violet-600 transition-colors w-full sm:w-auto flex items-center justify-center gap-2">
                观看演示
              </button>
            </div>
          </div>
        </div>
      </section>
    </div>
  );
}
