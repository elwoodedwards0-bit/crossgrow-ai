'use client';

import { useState, useEffect } from 'react';
import { useRouter } from 'next/navigation';

interface BrandProfile {
  id: string;
  name: string;
  logo?: string;
  brand_color?: string;
  font?: string;
  tone_of_voice?: string;
  banned_words: string[];
  banned_visuals: string[];
  created_at: string;
}

export default function BrandsPage() {
  const [brands, setBrands] = useState<BrandProfile[]>([]);
  const [loading, setLoading] = useState(true);
  const [selectedBrand, setSelectedBrand] = useState<BrandProfile | null>(null);
  const router = useRouter();

  useEffect(() => {
    fetchBrands();
  }, []);

  const fetchBrands = async () => {
    try {
      const response = await fetch('/api/brands');
      const data = await response.json();
      setBrands(data);
    } catch (error) {
      console.error('Error fetching brands:', error);
    } finally {
      setLoading(false);
    }
  };

  const handleCreateBrand = () => {
    router.push('/brands/new');
  };

  const handleEditBrand = (id: string) => {
    router.push(`/brands/${id}`);
  };

  const handleSelectBrand = (brand: BrandProfile) => {
    setSelectedBrand(brand);
  };

  const handleApplyBrand = () => {
    if (selectedBrand) {
      // 这里可以添加应用品牌的逻辑
      console.log('Applying brand:', selectedBrand);
      router.push('/generate');
    }
  };

  if (loading) {
    return (
      <div className="flex items-center justify-center min-h-screen">
        <div className="text-gray-500">Loading brands...</div>
      </div>
    );
  }

  return (
    <div className="max-w-7xl mx-auto py-6 sm:px-6 lg:px-8">
      <div className="px-4 py-6 sm:px-0">
        <div className="flex justify-between items-center mb-6">
          <h1 className="text-2xl font-semibold text-gray-900">Brand Library</h1>
          <button
            onClick={handleCreateBrand}
            className="px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700 focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2"
          >
            + New Brand
          </button>
        </div>

        {brands.length === 0 ? (
          <div className="text-center py-12">
            <p className="text-gray-500 mb-4">No brands yet</p>
            <button
              onClick={handleCreateBrand}
              className="px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700 focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2"
            >
              Create Your First Brand
            </button>
          </div>
        ) : (
          <div>
            <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6 mb-6">
              {brands.map((brand) => (
                <div
                  key={brand.id}
                  onClick={() => handleSelectBrand(brand)}
                  className={`bg-white shadow overflow-hidden sm:rounded-lg cursor-pointer transition-colors ${
                    selectedBrand?.id === brand.id
                      ? 'ring-2 ring-indigo-500'
                      : 'hover:shadow-lg'
                  }`}
                >
                  <div className="px-4 py-5 sm:p-6">
                    {/* Logo */}
                    <div className="flex justify-center mb-4">
                      {brand.logo ? (
                        <img
                          src={brand.logo}
                          alt={brand.name}
                          className="w-20 h-20 object-cover rounded-full"
                        />
                      ) : (
                        <div className="w-20 h-20 bg-gray-200 rounded-full flex items-center justify-center">
                          <svg className="w-10 h-10 text-gray-400" fill="currentColor" viewBox="0 0 20 20">
                            <path fillRule="evenodd" d="M10 9a3 3 0 100-6 3 3 0 000 6zm-7 9a7 7 0 1114 0H3z" clipRule="evenodd" />
                          </svg>
                        </div>
                      )}
                    </div>

                    {/* Brand Name */}
                    <div className="text-center mb-4">
                      <h3 className="text-lg font-medium text-gray-900">{brand.name}</h3>
                    </div>

                    {/* Brand Color */}
                    {brand.brand_color && (
                      <div className="mb-4">
                        <p className="text-sm font-medium text-gray-500 mb-1">Brand Color</p>
                        <div className="flex items-center space-x-2">
                          <div 
                            className="w-8 h-8 rounded-full border border-gray-300"
                            style={{ backgroundColor: brand.brand_color }}
                          />
                          <span className="text-sm text-gray-900">{brand.brand_color}</span>
                        </div>
                      </div>
                    )}

                    {/* Font */}
                    {brand.font && (
                      <div className="mb-4">
                        <p className="text-sm font-medium text-gray-500 mb-1">Font</p>
                        <p className="text-sm text-gray-900">{brand.font}</p>
                      </div>
                    )}

                    {/* Tone of Voice */}
                    {brand.tone_of_voice && (
                      <div className="mb-4">
                        <p className="text-sm font-medium text-gray-500 mb-1">Tone of Voice</p>
                        <p className="text-sm text-gray-900">{brand.tone_of_voice}</p>
                      </div>
                    )}

                    {/* Banned Words */}
                    {brand.banned_words.length > 0 && (
                      <div className="mb-4">
                        <p className="text-sm font-medium text-gray-500 mb-1">Banned Words</p>
                        <div className="flex flex-wrap gap-1">
                          {brand.banned_words.map((word, index) => (
                            <span key={index} className="px-2 py-1 bg-red-100 text-red-800 text-xs rounded-full">
                              {word}
                            </span>
                          ))}
                        </div>
                      </div>
                    )}

                    {/* Banned Visuals */}
                    {brand.banned_visuals.length > 0 && (
                      <div className="mb-4">
                        <p className="text-sm font-medium text-gray-500 mb-1">Banned Visuals</p>
                        <div className="flex flex-wrap gap-1">
                          {brand.banned_visuals.map((visual, index) => (
                            <span key={index} className="px-2 py-1 bg-red-100 text-red-800 text-xs rounded-full">
                              {visual}
                            </span>
                          ))}
                        </div>
                      </div>
                    )}

                    {/* Actions */}
                    <div className="flex justify-center">
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          handleEditBrand(brand.id);
                        }}
                        className="text-indigo-600 hover:text-indigo-900 text-sm font-medium"
                      >
                        Edit Brand
                      </button>
                    </div>
                  </div>
                </div>
              ))}
            </div>

            {/* Selected brand actions */}
            {selectedBrand && (
              <div className="mt-6 flex justify-end">
                <button
                  onClick={handleApplyBrand}
                  className="px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700 focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2"
                >
                  Apply Brand
                </button>
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
}