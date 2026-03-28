'use client';

import React, { useState } from 'react';
import { useResourceLock, LockIndicator } from '@/hooks/useResourceLock';
import { useToastContext } from '@/contexts/ToastContext';

interface Product {
  id: string;
  name: string;
  description: string;
  // ... other fields
}

export default function EditProductPage({ params }: { params: { id: string } }) {
  const { success, error } = useToastContext();
  const [product, setProduct] = useState<Product | null>(null);
  const [editingName, setEditingName] = useState('');
  const [editingDescription, setEditingDescription] = useState('');
  const [saving, setSaving] = useState(false);

  // 使用资源锁 Hook
  const {
    isLocked,
    isLockedByMe,
    loading: lockLoading,
    acquireLock,
    releaseLock,
  } = useResourceLock({
    resourceType: 'product',
    resourceId: params.id,
    autoAcquire: true,
    lockDuration: 1800, // 30 分钟
  });

  // 如果没有锁定权限，显示提示
  if (!isLockedByMe && !lockLoading) {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center">
        <div className="bg-white p-8 rounded-lg shadow-md max-w-md w-full">
          <div className="text-center">
            <svg className="mx-auto h-12 w-12 text-red-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2z" />
            </svg>
            <h3 className="mt-4 text-lg font-medium text-gray-900">资源已被锁定</h3>
            <p className="mt-2 text-sm text-gray-500">
              此商品正在被其他团队成员编辑，请稍后再试
            </p>
            <div className="mt-6">
              <button
                onClick={() => window.history.back()}
                className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700"
              >
                返回
              </button>
            </div>
          </div>
        </div>
      </div>
    );
  }

  const handleSave = async () => {
    setSaving(true);
    
    try {
      const response = await fetch(`/api/products/${params.id}`, {
        method: 'PUT',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': `Bearer ${localStorage.getItem('token')}`
        },
        body: JSON.stringify({
          name: editingName,
          // ... other fields
        })
      });

      if (response.ok) {
        success('保存成功');
      } else {
        error('保存失败');
      }
    } catch (err) {
      error('网络错误');
    } finally {
      setSaving(false);
    }
  };

  const handleLeave = () => {
    // 离开时自动释放锁
    releaseLock();
    window.history.back();
  };

  return (
    <div className="min-h-screen bg-gray-50">
      {/* Header with Lock Status */}
      <div className="bg-white shadow">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-6">
          <div className="flex justify-between items-center">
            <div className="flex items-center space-x-4">
              <button
                onClick={handleLeave}
                className="text-gray-600 hover:text-gray-900"
              >
                <svg className="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 19l-7-7m0 0l7-7m-7 7h18" />
                </svg>
              </button>
              <h1 className="text-3xl font-bold text-gray-900">编辑商品</h1>
            </div>
            
            {/* Lock Status Indicator */}
            <div className="flex items-center space-x-4">
              <LockIndicator
                isLocked={isLocked}
                isLockedByMe={isLockedByMe}
                userEmail={null}
              />
              
              {isLockedByMe && (
                <button
                  onClick={releaseLock}
                  className="text-sm text-gray-600 hover:text-gray-900 underline"
                >
                  释放锁
                </button>
              )}
            </div>
          </div>
        </div>
      </div>

      {/* Edit Form */}
      <div className="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-8">
        <div className="bg-white rounded-lg shadow p-6">
          {/* Lock Expiration Warning */}
          {isLockedByMe && (
            <div className="mb-6 bg-blue-50 border border-blue-200 rounded-md p-4">
              <div className="flex items-start">
                <svg className="w-5 h-5 text-blue-500 mt-0.5 mr-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                </svg>
                <div className="text-sm text-blue-800">
                  <p className="font-medium mb-1">您已锁定此资源进行编辑</p>
                  <p>锁将在 30 分钟后自动释放。如果您长时间不操作，锁也会自动过期。</p>
                </div>
              </div>
            </div>
          )}

          {/* Form Fields */}
          <div className="space-y-6">
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-2">
                商品名称
              </label>
              <input
                type="text"
                value={editingName}
                onChange={(e) => setEditingName(e.target.value)}
                className="w-full px-3 py-2 border border-gray-300 rounded-md focus:outline-none focus:ring-2 focus:ring-blue-500"
                placeholder="输入商品名称"
              />
            </div>

            <div>
              <label className="block text-sm font-medium text-gray-700 mb-2">
                商品描述
              </label>
              <textarea
                value={editingDescription}
                onChange={(e) => setEditingDescription(e.target.value)}
                className="w-full px-3 py-2 border border-gray-300 rounded-md focus:outline-none focus:ring-2 focus:ring-blue-500"
                rows={4}
                placeholder="输入商品描述"
              />
            </div>

            {/* Action Buttons */}
            <div className="flex justify-end space-x-3 pt-6 border-t">
              <button
                onClick={handleLeave}
                className="px-4 py-2 border border-gray-300 rounded-md text-gray-700 hover:bg-gray-50"
              >
                取消
              </button>
              <button
                onClick={handleSave}
                disabled={saving || !isLockedByMe}
                className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed"
              >
                {saving ? '保存中...' : '保存'}
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
