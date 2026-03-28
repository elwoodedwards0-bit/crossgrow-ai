'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';

interface CreateBrandForm {
  name: string;
  logo: string;
  brand_color: string;
  font: string;
  tone_of_voice: string;
  banned_words: string[];
  banned_visuals: string[];
}

export default function NewBrandPage() {
  const [formData, setFormData] = useState<CreateBrandForm>({
    name: '',
    logo: '',
    brand_color: '',
    font: '',
    tone_of_voice: '',
    banned_words: [],
    banned_visuals: [],
  });
  const [newBannedWord, setNewBannedWord] = useState('');
  const [newBannedVisual, setNewBannedVisual] = useState('');
  const router = useRouter();

  const handleInputChange = (e: React.ChangeEvent<HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement>) => {
    const { name, value } = e.target;
    setFormData(prev => ({ ...prev, [name]: value }));
  };

  const handleAddBannedWord = () => {
    if (newBannedWord.trim()) {
      setFormData(prev => ({
        ...prev,
        banned_words: [...prev.banned_words, newBannedWord.trim()]
      }));
      setNewBannedWord('');
    }
  };

  const handleRemoveBannedWord = (index: number) => {
    setFormData(prev => ({
      ...prev,
      banned_words: prev.banned_words.filter((_, i) => i !== index)
    }));
  };

  const handleAddBannedVisual = () => {
    if (newBannedVisual.trim()) {
      setFormData(prev => ({
        ...prev,
        banned_visuals: [...prev.banned_visuals, newBannedVisual.trim()]
      }));
      setNewBannedVisual('');
    }
  };

  const handleRemoveBannedVisual = (index: number) => {
    setFormData(prev => ({
      ...prev,
      banned_visuals: prev.banned_visuals.filter((_, i) => i !== index)
    }));
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    
    try {
      const response = await fetch('/api/brands', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
        },
        body: JSON.stringify({
          name: formData.name,
          logo: formData.logo,
          brand_color: formData.brand_color,
          font: formData.font,
          tone_of_voice: formData.tone_of_voice,
          banned_words: formData.banned_words,
          banned_visuals: formData.banned_visuals,
        }),
      });

      if (response.ok) {
        router.push('/brands');
      } else {
        console.error('Error creating brand');
        alert('Failed to create brand');
      }
    } catch (error) {
      console.error('Error:', error);
      alert('An error occurred');
    }
  };

  return (
    <div className="max-w-7xl mx-auto py-6 sm:px-6 lg:px-8">
      <div className="px-4 py-6 sm:px-0">
        <div className="flex justify-between items-center mb-6">
          <h1 className="text-2xl font-semibold text-gray-900">Create New Brand</h1>
          <button
            onClick={() => router.back()}
            className="px-4 py-2 bg-gray-600 text-white rounded-md hover:bg-gray-700 focus:outline-none focus:ring-2 focus:ring-gray-500 focus:ring-offset-2"
          >
            Cancel
          </button>
        </div>

        <div className="bg-white shadow overflow-hidden sm:rounded-lg">
          <form onSubmit={handleSubmit} className="px-4 py-5 sm:p-6">
            <div className="space-y-6">
              {/* Brand Name */}
              <div>
                <label htmlFor="name" className="block text-sm font-medium text-gray-700">
                  Brand Name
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

              {/* Logo URL */}
              <div>
                <label htmlFor="logo" className="block text-sm font-medium text-gray-700">
                  Logo URL
                </label>
                <input
                  type="url"
                  id="logo"
                  name="logo"
                  className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                  value={formData.logo}
                  onChange={handleInputChange}
                />
              </div>

              {/* Brand Color */}
              <div>
                <label htmlFor="brand_color" className="block text-sm font-medium text-gray-700">
                  Brand Color
                </label>
                <div className="mt-2 flex items-center space-x-3">
                  <input
                    type="color"
                    id="brand_color"
                    name="brand_color"
                    className="h-10 w-10 border border-gray-300 rounded cursor-pointer"
                    value={formData.brand_color}
                    onChange={handleInputChange}
                  />
                  <input
                    type="text"
                    id="brand_color_text"
                    name="brand_color"
                    className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                    value={formData.brand_color}
                    onChange={handleInputChange}
                    placeholder="#000000"
                  />
                </div>
              </div>

              {/* Font */}
              <div>
                <label htmlFor="font" className="block text-sm font-medium text-gray-700">
                  Font
                </label>
                <select
                  id="font"
                  name="font"
                  className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                  value={formData.font}
                  onChange={handleInputChange}
                >
                  <option value="">Select font</option>
                  <option value="Arial">Arial</option>
                  <option value="Helvetica">Helvetica</option>
                  <option value="Georgia">Georgia</option>
                  <option value="Times New Roman">Times New Roman</option>
                  <option value="Courier New">Courier New</option>
                </select>
              </div>

              {/* Tone of Voice */}
              <div>
                <label htmlFor="tone_of_voice" className="block text-sm font-medium text-gray-700">
                  Tone of Voice
                </label>
                <textarea
                  id="tone_of_voice"
                  name="tone_of_voice"
                  rows={3}
                  className="mt-1 block w-full border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                  value={formData.tone_of_voice}
                  onChange={handleInputChange}
                  placeholder="Describe your brand's tone of voice..."
                />
              </div>

              {/* Banned Words */}
              <div>
                <label className="block text-sm font-medium text-gray-700">
                  Banned Words
                </label>
                <div className="mt-2">
                  <div className="flex space-x-2">
                    <input
                      type="text"
                      value={newBannedWord}
                      onChange={(e) => setNewBannedWord(e.target.value)}
                      className="flex-1 border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                      placeholder="Enter banned word"
                    />
                    <button
                      type="button"
                      onClick={handleAddBannedWord}
                      className="px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700 focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2"
                    >
                      Add
                    </button>
                  </div>
                  <div className="mt-2 space-y-2">
                    {formData.banned_words.map((word, index) => (
                      <div key={index} className="flex items-center justify-between bg-red-50 px-3 py-2 rounded-md">
                        <span className="text-sm text-red-900">{word}</span>
                        <button
                          type="button"
                          onClick={() => handleRemoveBannedWord(index)}
                          className="text-red-600 hover:text-red-800"
                        >
                          Remove
                        </button>
                      </div>
                    ))}
                  </div>
                </div>
              </div>

              {/* Banned Visuals */}
              <div>
                <label className="block text-sm font-medium text-gray-700">
                  Banned Visuals
                </label>
                <div className="mt-2">
                  <div className="flex space-x-2">
                    <input
                      type="text"
                      value={newBannedVisual}
                      onChange={(e) => setNewBannedVisual(e.target.value)}
                      className="flex-1 border border-gray-300 rounded-md shadow-sm py-2 px-3 focus:outline-none focus:ring-indigo-500 focus:border-indigo-500 sm:text-sm"
                      placeholder="Enter banned visual element"
                    />
                    <button
                      type="button"
                      onClick={handleAddBannedVisual}
                      className="px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700 focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2"
                    >
                      Add
                    </button>
                  </div>
                  <div className="mt-2 space-y-2">
                    {formData.banned_visuals.map((visual, index) => (
                      <div key={index} className="flex items-center justify-between bg-red-50 px-3 py-2 rounded-md">
                        <span className="text-sm text-red-900">{visual}</span>
                        <button
                          type="button"
                          onClick={() => handleRemoveBannedVisual(index)}
                          className="text-red-600 hover:text-red-800"
                        >
                          Remove
                        </button>
                      </div>
                    ))}
                  </div>
                </div>
              </div>
            </div>

            <div className="mt-6 flex justify-end">
              <button
                type="submit"
                className="px-4 py-2 bg-indigo-600 text-white rounded-md hover:bg-indigo-700 focus:outline-none focus:ring-2 focus:ring-indigo-500 focus:ring-offset-2"
              >
                Create Brand
              </button>
            </div>
          </form>
        </div>
      </div>
    </div>
  );
}