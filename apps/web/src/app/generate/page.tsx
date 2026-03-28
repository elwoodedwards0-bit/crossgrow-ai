'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';

interface GenerateForm {
  productId: string;
  platform: string;
  market: string;
  outputType: string;
  style: string;
}

export default function GeneratePage() {
  const [formData, setFormData] = useState<GenerateForm>({
    productId: '',
    platform: '',
    market: '',
    outputType: '',
    style: '',
  });
  const [loading, setLoading] = useState(false);
  const router = useRouter();

  const handleInputChange = (e: React.ChangeEvent<HTMLSelectElement>) => {
    const { name, value } = e.target;
    setFormData(prev => ({ ...prev, [name]: value }));
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    
    if (!formData.productId || !formData.platform || !formData.market || !formData.outputType) {
      alert('Please fill in all required fields');
      return;
    }

    setLoading(true);
    
    try {
      const response = await fetch('/api/generation-tasks', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          product_id: formData.productId,
          type: formData.outputType,
          platform: formData.platform,
          style: formData.style,
        }),
      });

      if (response.ok) {
        const data = await response.json();
        router.push(`/generate/${data.id}`);
      } else {
        console.error('Error creating generation task');
        alert('Failed to create generation task');
      }
    } catch (error) {
      console.error('Error:', error);
      alert('An error occurred');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="max-w-7xl mx-auto py-6 sm:px-6 lg:px-8">
      <div className="px-4 py-6 sm:px-0">
        <div className="flex justify-between items-center mb-6">
          <h1 className="text-2xl font-semibold text-gray-900">Generate Content</h1>
          <button
            onClick={() => router.back()}
            className="px-4 py-2 bg-gray-600 text-white rounded-md hover:bg-gray-700 focus:outline-none focus:ring-2 focus:ring-gray-500 focus:ring-offset-2"
          >
            Back
          </button>
        </div>

        <div className="bg-white shadow overflow-hidden sm:rounded-lg">
          <form onSubmit={handleSubmit} className="px-4 py-5 sm:p-6">
            <div className="space-y-6">
              <div>
                <label htmlFor="productId" className="block text-sm font-medium text-gray-700">
                  Select Product
                </label>
                <select
                  id="productId"
                  name="productId"
                  required
                  className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                  value={formData.productId}
                  onChange={handleInputChange}
                >
                  <option value="">Select a product</option>
                  {/* 这里应该从API获取产品列表 */}
                  <option value="1">Wireless Earbuds</option>
                  <option value="2">Smart Watch</option>
                  <option value="3">Bluetooth Speaker</option>
                </select>
              </div>

              <div>
                <label htmlFor="platform" className="block text-sm font-medium text-gray-700">
                  Target Platform
                </label>
                <select
                  id="platform"
                  name="platform"
                  required
                  className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                  value={formData.platform}
                  onChange={handleInputChange}
                >
                  <option value="">Select platform</option>
                  <option value="amazon">Amazon</option>
                  <option value="tiktok">TikTok</option>
                  <option value="shopify">Shopify</option>
                  <option value="temu">Temu</option>
                  <option value="shopee">Shopee</option>
                </select>
              </div>

              <div>
                <label htmlFor="market" className="block text-sm font-medium text-gray-700">
                  Target Market
                </label>
                <select
                  id="market"
                  name="market"
                  required
                  className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                  value={formData.market}
                  onChange={handleInputChange}
                >
                  <option value="">Select market</option>
                  <option value="US">United States</option>
                  <option value="EU">Europe</option>
                  <option value="JP">Japan</option>
                  <option value="SEA">Southeast Asia</option>
                </select>
              </div>

              <div>
                <label htmlFor="outputType" className="block text-sm font-medium text-gray-700">
                  Output Type
                </label>
                <select
                  id="outputType"
                  name="outputType"
                  required
                  className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                  value={formData.outputType}
                  onChange={handleInputChange}
                >
                  <option value="">Select output type</option>
                  <option value="image">Image</option>
                  <option value="video">Video</option>
                  <option value="copy">Copy</option>
                  <option value="localize">Localize</option>
                </select>
              </div>

              <div>
                <label htmlFor="style" className="block text-sm font-medium text-gray-700">
                  Style Template
                </label>
                <select
                  id="style"
                  name="style"
                  className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                  value={formData.style}
                  onChange={handleInputChange}
                >
                  <option value="">Select style (optional)</option>
                  <option value="modern">Modern</option>
                  <option value="classic">Classic</option>
                  <option value="minimalist">Minimalist</option>
                  <option value="vibrant">Vibrant</option>
                </select>
              </div>
            </div>

            <div className="mt-6 flex justify-end">
              <button
                type="submit"
                disabled={loading}
                className="px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700 focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2 disabled:opacity-50 disabled:cursor-not-allowed"
              >
                {loading ? 'Generating...' : 'Generate Content'}
              </button>
            </div>
          </form>
        </div>
      </div>
    </div>
  );
}