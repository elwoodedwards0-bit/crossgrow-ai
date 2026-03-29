'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import { useAuth } from '@/contexts/AuthContext';

interface CreateProductForm {
  name: string;
  category: string;
  sellPoints: string[];
  market: string;
  language: string;
  images: string[];
  link: string;
}

export default function NewProductPage() {
  const [formData, setFormData] = useState<CreateProductForm>({
    name: '',
    category: '',
    sellPoints: [],
    market: '',
    language: '',
    images: [],
    link: '',
  });
  const [newSellPoint, setNewSellPoint] = useState('');
  const router = useRouter();
  const { user } = useAuth();

  const handleInputChange = (e: React.ChangeEvent<HTMLInputElement | HTMLSelectElement>) => {
    const { name, value } = e.target;
    setFormData(prev => ({ ...prev, [name]: value }));
  };

  const handleAddSellPoint = () => {
    if (newSellPoint.trim()) {
      setFormData(prev => ({
        ...prev,
        sellPoints: [...prev.sellPoints, newSellPoint.trim()]
      }));
      setNewSellPoint('');
    }
  };

  const handleRemoveSellPoint = (index: number) => {
    setFormData(prev => ({
      ...prev,
      sellPoints: prev.sellPoints.filter((_, i) => i !== index)
    }));
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    
    try {
      const headers: HeadersInit = {
        'Content-Type': 'application/json',
      };
      
      const token = localStorage.getItem('token');
      if (token) {
        headers['Authorization'] = `Bearer ${token}`;
      }
      
      const response = await fetch('/api/products', {
        method: 'POST',
        headers,
        body: JSON.stringify({
          user_id: user?.id,
          name: formData.name,
          category: formData.category,
          sell_points: formData.sellPoints,
          market: formData.market,
          language: formData.language,
          images: formData.images,
          link: formData.link,
        }),
      });

      if (response.ok) {
        router.push('/products');
      } else {
        console.error('Error creating product');
      }
    } catch (error) {
      console.error('Error:', error);
    }
  };

  return (
    <div className="max-w-7xl mx-auto py-6 sm:px-6 lg:px-8">
      <div className="px-4 py-6 sm:px-0">
        <div className="flex justify-between items-center mb-6">
          <h1 className="text-2xl font-semibold text-gray-900">Create New Product</h1>
          <button
            onClick={() => router.back()}
            className="px-4 py-2 bg-gray-600 text-white rounded-md hover:bg-gray-700 focus:outline-none focus:ring-2 focus:ring-gray-500 focus:ring-offset-2"
          >
            Cancel
          </button>
        </div>

        <div className="bg-white shadow overflow-hidden sm:rounded-lg">
          <form onSubmit={handleSubmit} className="px-4 py-5 sm:p-6">
            <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
              <div>
                <label htmlFor="name" className="block text-sm font-medium text-gray-700">
                  Product Name
                </label>
                <input
                  type="text"
                  id="name"
                  name="name"
                  required
                  className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                  value={formData.name}
                  onChange={handleInputChange}
                />
              </div>

              <div>
                <label htmlFor="category" className="block text-sm font-medium text-gray-700">
                  Category
                </label>
                <input
                  type="text"
                  id="category"
                  name="category"
                  required
                  className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                  value={formData.category}
                  onChange={handleInputChange}
                />
              </div>

              <div>
                <label htmlFor="market" className="block text-sm font-medium text-gray-700">
                  Market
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
                <label htmlFor="language" className="block text-sm font-medium text-gray-700">
                  Language
                </label>
                <select
                  id="language"
                  name="language"
                  required
                  className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                  value={formData.language}
                  onChange={handleInputChange}
                >
                  <option value="">Select language</option>
                  <option value="en">English</option>
                  <option value="es">Spanish</option>
                  <option value="fr">French</option>
                  <option value="ja">Japanese</option>
                </select>
              </div>
            </div>

            <div className="mt-6">
              <label className="block text-sm font-medium text-gray-700">
                Sell Points
              </label>
              <div className="mt-2">
                <div className="flex space-x-2">
                  <input
                    type="text"
                    value={newSellPoint}
                    onChange={(e) => setNewSellPoint(e.target.value)}
                    className="flex-1 border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                    placeholder="Enter sell point"
                  />
                  <button
                    type="button"
                    onClick={handleAddSellPoint}
                    className="px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700 focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2"
                  >
                    Add
                  </button>
                </div>
                <div className="mt-2 space-y-2">
                  {formData.sellPoints.map((point, index) => (
                    <div key={index} className="flex items-center justify-between bg-gray-50 px-3 py-2 rounded-md">
                      <span className="text-sm text-gray-900">{point}</span>
                      <button
                        type="button"
                        onClick={() => handleRemoveSellPoint(index)}
                        className="text-red-600 hover:text-red-800"
                      >
                        Remove
                      </button>
                    </div>
                  ))}
                </div>
              </div>
            </div>

            <div className="mt-6">
              <label htmlFor="link" className="block text-sm font-medium text-gray-700">
                Product Link
              </label>
              <input
                type="url"
                id="link"
                name="link"
                className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                value={formData.link}
                onChange={handleInputChange}
              />
            </div>

            <div className="mt-6">
              <label htmlFor="images" className="block text-sm font-medium text-gray-700">
                Images (optional)
              </label>
              <input
                type="text"
                id="images"
                name="images"
                className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                value={formData.images.join(',')}
                onChange={(e) => setFormData(prev => ({ ...prev, images: e.target.value.split(',') }))}
                placeholder="Enter image URLs separated by commas"
              />
            </div>

            <div className="mt-6 flex justify-end">
              <button
                type="submit"
                className="px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700 focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2"
              >
                Create Product
              </button>
            </div>
          </form>
        </div>
      </div>
    </div>
  );
}