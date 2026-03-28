'use client';

import { useState, useEffect } from 'react';
import { useRouter } from 'next/navigation';
import { 
  Sparkles, 
  Plus, 
  TrendingUp, 
  CheckCircle, 
  LayoutTemplate,
  Clock,
  MoreVertical,
  ArrowRight,
  Zap,
  BarChart3
} from 'lucide-react';
import { useAuth } from '@/contexts/AuthContext';

interface DashboardStats {
  todayTasks: number;
  successRate: number;
  popularTemplates: string[];
  recentAssets: Array<{
    id: string;
    productName: string;
    assetType: string;
    createdAt: string;
  }>;
  // API 可能返回的字段
  total_products?: number;
  total_tasks?: number;
  successful_tasks?: number;
  failed_tasks?: number;
}

export default function DashboardPage() {
  const [stats, setStats] = useState<DashboardStats>({
    todayTasks: 0,
    successRate: 0,
    popularTemplates: [],
    recentAssets: [],
  });
  const [loading, setLoading] = useState(true);
  const router = useRouter();
  const { token, isAuthenticated } = useAuth();

  useEffect(() => {
    // 如果未登录，跳转到登录页
    if (!isAuthenticated && !loading) {
      router.push('/login');
    } else if (isAuthenticated) {
      fetchDashboardStats();
    }
  }, [isAuthenticated, loading]);

  const fetchDashboardStats = async () => {
    try {
      const headers: HeadersInit = {
        'Content-Type': 'application/json',
      };
      
      // 添加认证 token
      if (token) {
        headers['Authorization'] = `Bearer ${token}`;
      }
      
      const response = await fetch('/api/dashboard', { headers });
      
      // 检查响应状态
      if (!response.ok) {
        console.error('Dashboard API error:', response.status, response.statusText);
        setLoading(false);
        return;
      }
      
      // 检查内容类型
      const contentType = response.headers.get('content-type');
      if (!contentType || !contentType.includes('application/json')) {
        console.error('Invalid response content type:', contentType);
        setLoading(false);
        return;
      }
      
      const text = await response.text();
      if (!text) {
        console.warn('Empty response from dashboard API');
        setLoading(false);
        return;
      }
      
      const data = JSON.parse(text);
      
      // 处理 API 返回的数据，兼容不同的字段名
      const transformedData: DashboardStats = {
        todayTasks: data.todayTasks ?? data.total_tasks ?? 0,
        successRate: data.successRate ?? (
          (data.total_tasks && data.total_tasks > 0) 
            ? (data.successful_tasks / data.total_tasks * 100) 
            : 0
        ),
        popularTemplates: data.popularTemplates ?? [],
        recentAssets: data.recentAssets ?? [],
        // 保留原始字段
        total_products: data.total_products,
        total_tasks: data.total_tasks,
        successful_tasks: data.successful_tasks,
        failed_tasks: data.failed_tasks,
      };
      setStats(transformedData);
    } catch (error) {
      console.error('Error fetching dashboard stats:', error);
    } finally {
      setLoading(false);
    }
  };

  const handleCreateProduct = () => {
    router.push('/products/new');
  };

  const handleCreateGenerationTask = () => {
    router.push('/generate');
  };

  if (loading) {
    return (
      <div className="min-h-[calc(100vh-4rem)] flex items-center justify-center bg-slate-50/50">
        <div className="flex flex-col items-center gap-4">
          <div className="w-12 h-12 border-4 border-violet-200 border-t-violet-600 rounded-full animate-spin" />
          <p className="text-slate-500 font-medium">加载中...</p>
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-[calc(100vh-4rem)] bg-slate-50/50">
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
        {/* Header */}
        <div className="flex flex-col md:flex-row md:items-center md:justify-between gap-4 mb-8">
          <div>
            <h1 className="text-3xl font-bold text-slate-900 flex items-center gap-3">
              <Sparkles className="w-8 h-8 text-violet-600" />
              仪表盘
            </h1>
            <p className="text-slate-500 mt-1">欢迎回来，这里是您的创作中心</p>
          </div>
          <div className="flex items-center gap-3">
            <button 
              onClick={handleCreateProduct}
              className="btn btn-secondary"
            >
              <Plus className="w-4 h-4" />
              新建产品
            </button>
            <button 
              onClick={handleCreateGenerationTask}
              className="btn shadow-lg shadow-violet-500/30"
            >
              <Zap className="w-4 h-4" />
              开始生成
            </button>
          </div>
        </div>

        {/* Stats Cards */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-6 mb-8">
          <div className="card card-hover group">
            <div className="flex items-center justify-between mb-4">
              <div className="w-12 h-12 rounded-xl bg-violet-100 flex items-center justify-center group-hover:bg-violet-200 transition-colors">
                <TrendingUp className="w-6 h-6 text-violet-600" />
              </div>
              <span className="text-3xl font-bold text-slate-900">{stats.todayTasks}</span>
            </div>
            <p className="text-slate-500 text-sm">今日任务</p>
            <div className="mt-4 flex items-center gap-1 text-sm text-emerald-600">
              <TrendingUp className="w-4 h-4" />
              <span>比昨日 +12%</span>
            </div>
          </div>

          <div className="card card-hover group">
            <div className="flex items-center justify-between mb-4">
              <div className="w-12 h-12 rounded-xl bg-emerald-100 flex items-center justify-center group-hover:bg-emerald-200 transition-colors">
                <CheckCircle className="w-6 h-6 text-emerald-600" />
              </div>
              <span className="text-3xl font-bold text-slate-900">
                {typeof stats.successRate === 'number' ? stats.successRate.toFixed(1) : '0.0'}%
              </span>
            </div>
            <p className="text-slate-500 text-sm">成功率</p>
            <div className="mt-4 flex items-center gap-1 text-sm text-emerald-600">
              <CheckCircle className="w-4 h-4" />
              <span>生成质量优秀</span>
            </div>
          </div>

          <div className="card card-hover group">
            <div className="flex items-center justify-between mb-4">
              <div className="w-12 h-12 rounded-xl bg-cyan-100 flex items-center justify-center group-hover:bg-cyan-200 transition-colors">
                <LayoutTemplate className="w-6 h-6 text-cyan-600" />
              </div>
              <span className="text-3xl font-bold text-slate-900">{stats.popularTemplates.length}</span>
            </div>
            <p className="text-slate-500 text-sm">活跃模板</p>
            <div className="mt-4 flex items-center gap-1 text-sm text-cyan-600">
              <LayoutTemplate className="w-4 h-4" />
              <span>模板库丰富</span>
            </div>
          </div>
        </div>

        {/* Quick Actions & Popular Templates */}
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 mb-8">
          {/* Quick Actions */}
          <div className="card">
            <div className="flex items-center gap-3 mb-6">
              <div className="w-10 h-10 rounded-xl bg-violet-100 flex items-center justify-center">
                <Zap className="w-5 h-5 text-violet-600" />
              </div>
              <div>
                <h3 className="text-lg font-semibold text-slate-900">快捷操作</h3>
                <p className="text-sm text-slate-500">快速开始您的创作</p>
              </div>
            </div>
            <div className="space-y-3">
              <button 
                onClick={handleCreateProduct}
                className="w-full flex items-center gap-3 p-4 rounded-xl bg-slate-50 hover:bg-violet-50 border border-slate-200 hover:border-violet-200 transition-all group"
              >
                <div className="w-10 h-10 rounded-lg bg-white flex items-center justify-center shadow-sm group-hover:shadow-md transition-shadow">
                  <Plus className="w-5 h-5 text-violet-600" />
                </div>
                <div className="flex-1 text-left">
                  <p className="font-medium text-slate-900">新建产品</p>
                  <p className="text-sm text-slate-500">创建一个新的产品信息</p>
                </div>
                <ArrowRight className="w-5 h-5 text-slate-400 group-hover:text-violet-600 group-hover:translate-x-1 transition-all" />
              </button>

              <button 
                onClick={handleCreateGenerationTask}
                className="w-full flex items-center gap-3 p-4 rounded-xl bg-slate-50 hover:bg-cyan-50 border border-slate-200 hover:border-cyan-200 transition-all group"
              >
                <div className="w-10 h-10 rounded-lg bg-white flex items-center justify-center shadow-sm group-hover:shadow-md transition-shadow">
                  <Sparkles className="w-5 h-5 text-cyan-600" />
                </div>
                <div className="flex-1 text-left">
                  <p className="font-medium text-slate-900">内容生成</p>
                  <p className="text-sm text-slate-500">AI智能生成营销内容</p>
                </div>
                <ArrowRight className="w-5 h-5 text-slate-400 group-hover:text-cyan-600 group-hover:translate-x-1 transition-all" />
              </button>
            </div>
          </div>

          {/* Popular Templates */}
          <div className="card">
            <div className="flex items-center justify-between mb-6">
              <div className="flex items-center gap-3">
                <div className="w-10 h-10 rounded-xl bg-cyan-100 flex items-center justify-center">
                  <LayoutTemplate className="w-5 h-5 text-cyan-600" />
                </div>
                <div>
                  <h3 className="text-lg font-semibold text-slate-900">热门模板</h3>
                  <p className="text-sm text-slate-500">最受欢迎的模板</p>
                </div>
              </div>
              <button className="text-sm text-violet-600 hover:text-violet-700 font-medium">
                查看全部
              </button>
            </div>
            <div className="space-y-3">
              {stats.popularTemplates.length === 0 ? (
                <div className="text-center py-8 text-slate-400">
                  <LayoutTemplate className="w-12 h-12 mx-auto mb-3 opacity-50" />
                  <p>暂无热门模板</p>
                </div>
              ) : (
                stats.popularTemplates.map((template, index) => (
                  <div 
                    key={index}
                    className="flex items-center justify-between p-4 rounded-xl bg-slate-50 hover:bg-violet-50 border border-slate-200 hover:border-violet-200 transition-all group cursor-pointer"
                  >
                    <div className="flex items-center gap-3">
                      <div className="w-10 h-10 rounded-lg bg-white flex items-center justify-center shadow-sm">
                        <span className="text-lg font-bold text-violet-600">{index + 1}</span>
                      </div>
                      <div>
                        <p className="font-medium text-slate-900">{template}</p>
                        <p className="text-sm text-slate-500">{100 - index * 15} 次使用</p>
                      </div>
                    </div>
                    <button className="px-4 py-2 text-sm font-medium text-violet-600 bg-violet-50 hover:bg-violet-100 rounded-lg transition-colors opacity-0 group-hover:opacity-100">
                      使用
                    </button>
                  </div>
                ))
              )}
            </div>
          </div>
        </div>

        {/* Recent Assets */}
        <div className="card">
          <div className="flex items-center justify-between mb-6">
            <div className="flex items-center gap-3">
              <div className="w-10 h-10 rounded-xl bg-emerald-100 flex items-center justify-center">
                <BarChart3 className="w-5 h-5 text-emerald-600" />
              </div>
              <div>
                <h3 className="text-lg font-semibold text-slate-900">最近素材</h3>
                <p className="text-sm text-slate-500">最近生成的内容素材</p>
              </div>
            </div>
            <button className="text-sm text-violet-600 hover:text-violet-700 font-medium">
              查看全部
            </button>
          </div>

          <div className="overflow-hidden rounded-xl border border-slate-200">
            <table className="w-full">
              <thead className="bg-slate-50">
                <tr>
                  <th className="px-6 py-4 text-left text-xs font-semibold text-slate-500 uppercase tracking-wider">
                    产品名称
                  </th>
                  <th className="px-6 py-4 text-left text-xs font-semibold text-slate-500 uppercase tracking-wider">
                    类型
                  </th>
                  <th className="px-6 py-4 text-left text-xs font-semibold text-slate-500 uppercase tracking-wider">
                    创建时间
                  </th>
                  <th className="px-6 py-4 text-left text-xs font-semibold text-slate-500 uppercase tracking-wider">
                    操作
                  </th>
                </tr>
              </thead>
              <tbody className="divide-y divide-slate-200 bg-white">
                {stats.recentAssets.length === 0 ? (
                  <tr>
                    <td colSpan={4} className="px-6 py-12 text-center">
                      <div className="flex flex-col items-center">
                        <div className="w-16 h-16 rounded-full bg-slate-100 flex items-center justify-center mb-4">
                          <BarChart3 className="w-8 h-8 text-slate-400" />
                        </div>
                        <p className="text-slate-500 font-medium">暂无素材</p>
                        <p className="text-slate-400 text-sm mt-1">开始创建您的第一个素材</p>
                        <button 
                          onClick={handleCreateGenerationTask}
                          className="mt-4 px-4 py-2 bg-violet-600 text-white text-sm font-medium rounded-lg hover:bg-violet-700 transition-colors"
                        >
                          开始生成
                        </button>
                      </div>
                    </td>
                  </tr>
                ) : (
                  stats.recentAssets.map((asset) => (
                    <tr key={asset.id} className="hover:bg-slate-50 transition-colors">
                      <td className="px-6 py-4">
                        <div className="flex items-center gap-3">
                          <div className="w-10 h-10 rounded-lg bg-gradient-to-br from-violet-100 to-cyan-100 flex items-center justify-center">
                            <span className="text-lg font-bold text-violet-600">
                              {asset.productName.charAt(0).toUpperCase()}
                            </span>
                          </div>
                          <span className="font-medium text-slate-900">{asset.productName}</span>
                        </div>
                      </td>
                      <td className="px-6 py-4">
                        <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium bg-violet-100 text-violet-800">
                          {asset.assetType}
                        </span>
                      </td>
                      <td className="px-6 py-4">
                        <div className="flex items-center gap-2 text-slate-500">
                          <Clock className="w-4 h-4" />
                          {new Date(asset.createdAt).toLocaleDateString('zh-CN')}
                        </div>
                      </td>
                      <td className="px-6 py-4">
                        <div className="flex items-center gap-2">
                          <button className="p-2 text-slate-400 hover:text-violet-600 hover:bg-violet-50 rounded-lg transition-colors">
                            <MoreVertical className="w-4 h-4" />
                          </button>
                        </div>
                      </td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        </div>
      </div>
    </div>
  );
}
