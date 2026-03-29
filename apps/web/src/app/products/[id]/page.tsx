'use client';

import { useState, useEffect } from 'react';
import { useParams, useRouter } from 'next/navigation';
import Link from 'next/link';
import { useAuth } from '@/contexts/Auth';

interface Product {
  id: string;
  name: string;
  category: string;
  sell_points: string;
  market: string;
  language: string;
  images: string;
  link?: string;
  brand_id?: string;
  created_at: string;
  updated_at: string;
}

interface CreativeStrategy {
  id: string;
  hook: string;
  core_message: string;
  scene_plan: string;
  shot_plan: string;
  emotion_tone: string;
  cta: string;
  score: number;
  created_at: string;
}

export default function ProductDetailPage() {
  const params = useParams();
  const router = useRouter();
  const { token } = useAuth();
  const [product, setProduct] = useState<Product | null>(null);
  const [strategies, setStrategies] = useState<CreativeStrategy[]>([]);
  const [loading, setLoading] = useState(true);
  const [generating, setGenerating] = useState(false);

  useEffect(() => {
    if (params.id) {
      fetchProductDetails(params.id as string);
      fetchStrategies(params.id as string);
    }
  }, [params.id]);

  const fetchProductDetails = async (productId: string) => {
    try {
      const headers: HeadersInit = {
        'Content-Type': 'application/json',
      };
      
      if (token) {
        headers['Authorization'] = `Bearer ${token}`;
      }
      
      const response = await fetch(`/api/products/${productId}`, { headers });
      if (response.ok) {
        const data = await response.json();
        setProduct(data);
      }
    } catch (error) {
      console.error('Error fetching product:', error);
    } finally {
      setLoading(false);
    }
  };

  const fetchStrategies = async (productId: string) => {
    try {
      const headers: HeadersInit = {
        'Content-Type': 'application/json',
      };
      
      if (token) {
        headers['Authorization'] = `Bearer ${token}`;
      }
      
      const response = await fetch(`/api/products/${productId}/strategies`, { headers });
      if (response.ok) {
        const data = await response.json();
        setStrategies(data);
      }
    } catch (error) {
      console.error('Error fetching strategies:', error);
    }
  };

  const handleGenerateStrategies = async () => {
    if (!product) return;
    
    setGenerating(true);
    try {
      const response = await fetch(`/api/products/${product.id}/strategies`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
      });
      
      if (response.ok) {
        await fetchStrategies(product.id);
      }
    } catch (error) {
      console.error('Error generating strategies:', error);
    } finally {
      setGenerating(false);
    }
  };

  const handleDelete = async () => {
    if (!product || !confirm('Are you sure you want to delete this product?')) return;
    
    try {
      const response = await fetch(`/api/products/${product.id}`, {
        method: 'DELETE',
      });
      
      if (response.ok) {
        router.push('/products');
      }
    } catch (error) {
      console.error('Error deleting product:', error);
    }
  };

  if (loading) {
    return (
      <div className="flex items-center justify-center min-h-screen">
        <div className="text-gray-500">Loading product details...</div>
      </div>
    );
  }

  if (!product) {
    return (
      <div className="max-w-7xl mx-auto py-6 sm:px-6 lg:px-8">
        <div className="text-center">
          <h2 className="text-2xl font-semibold text-gray-900">Product not found</h2>
          <Link href="/products" className="mt-4 inline-block text-indigo-600 hover:text-indigo-500">
            ← Back to products
          </Link>
        </div>
      </div>
    );
  }

  return (
    <div className="max-w-7xl mx-auto py-6 sm:px-6 lg:px-8">
      {/* Header */}
      <div className="px-4 py-6 sm:px-0">
        <div className="flex justify-between items-center mb-6">
          <div>
            <h1 className="text-3xl font-bold text-gray-900">{product.name}</h1>
            <p className="text-gray-600 mt-1">Category: {product.category}</p>
          </div>
          <div className="flex space-x-3">
            <Link
              href={`/products/${product.id}/edit`}
              className="px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700"
            >
              Edit Product
            </Link>
            <button
              onClick={handleDelete}
              className="px-4 py-2 bg-red-600 text-white rounded-md hover:bg-red-700"
            >
              Delete
            </button>
          </div>
        </div>

        {/* Product Details */}
        <div className="bg-white shadow rounded-lg p-6 mb-6">
          <h2 className="text-xl font-semibold mb-4">Product Information</h2>
          
          <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
            <div>
              <label className="block text-sm font-medium text-gray-700">Name</label>
              <p className="mt-1 text-gray-900">{product.name}</p>
            </div>
            
            <div>
              <label className="block text-sm font-medium text-gray-700">Category</label>
              <p className="mt-1 text-gray-900">{product.category}</p>
            </div>
            
            <div className="md:col-span-2">
              <label className="block text-sm font-medium text-gray-700">Sell Points</label>
              <p className="mt-1 text-gray-900 whitespace-pre-wrap">{product.sell_points}</p>
            </div>
            
            <div>
              <label className="block text-sm font-medium text-gray-700">Market</label>
              <p className="mt-1 text-gray-900">{product.market}</p>
            </div>
            
            <div>
              <label className="block text-sm font-medium text-gray-700">Language</label>
              <p className="mt-1 text-gray-900">{product.language}</p>
            </div>
            
            {product.link && (
              <div className="md:col-span-2">
                <label className="block text-sm font-medium text-gray-700">Link</label>
                <a 
                  href={product.link} 
                  target="_blank" 
                  rel="noopener noreferrer"
                  className="mt-1 text-indigo-600 hover:text-indigo-500"
                >
                  {product.link}
                </a>
              </div>
            )}
          </div>
        </div>

        {/* Creative Strategies */}
        <div className="bg-white shadow rounded-lg p-6 mb-6">
          <div className="flex justify-between items-center mb-4">
            <h2 className="text-xl font-semibold">Creative Strategies</h2>
            <button
              onClick={handleGenerateStrategies}
              disabled={generating}
              className="px-4 py-2 bg-green-600 text-white rounded-md hover:bg-green-700 disabled:bg-gray-400"
            >
              {generating ? 'Generating...' : 'Generate New Strategies'}
            </button>
          </div>

          {strategies.length === 0 ? (
            <div className="text-center py-8 text-gray-500">
              No strategies yet. Click "Generate New Strategies" to create some.
            </div>
          ) : (
            <div className="space-y-4">
              {strategies.map((strategy) => (
                <div key={strategy.id} className="border rounded-lg p-4 hover:shadow-md transition-shadow">
                  <div className="flex justify-between items-start mb-2">
                    <h3 className="font-semibold text-lg">{strategy.hook}</h3>
                    <span className="px-2 py-1 bg-yellow-100 text-yellow-800 text-sm rounded-full">
                      Score: {strategy.score}
                    </span>
                  </div>
                  
                  <div className="space-y-2">
                    <div>
                      <strong className="text-sm text-gray-600">Core Message:</strong>
                      <p className="text-gray-900">{strategy.core_message}</p>
                    </div>
                    
                    <div>
                      <strong className="text-sm text-gray-600">Emotion & Tone:</strong>
                      <p className="text-gray-900">{strategy.emotion_tone}</p>
                    </div>
                    
                    <div>
                      <strong className="text-sm text-gray-600">Call to Action:</strong>
                      <p className="text-gray-900">{strategy.cta}</p>
                    </div>
                  </div>
                  
                  <div className="mt-4 flex space-x-3">
                    <Link
                      href={`/generate/${strategy.id}`}
                      className="text-indigo-600 hover:text-indigo-500 text-sm"
                    >
                      Generate Content →
                    </Link>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>

        {/* Back Link */}
        <div className="mt-6">
          <Link href="/products" className="text-indigo-600 hover:text-indigo-500">
            ← Back to all products
          </Link>
        </div>
      </div>
    </div>
  );
}
