import { useState } from 'react';

export const useSearch = <T>(
  searchFn: (query: string) => Promise<any>
) => {
  const [results, setResults] = useState<T[]>([]);
  const [loading, setLoading] = useState(false);
  const [query, setQuery] = useState('');

  const search = async (q: string) => {
    setQuery(q);
    if (!q) {
      setResults([]);
      return;
    }
    setLoading(true);
    try {
      const res = await searchFn(q);
      setResults(res.data?.topics || res.data || []);
    } catch (err) {
      console.error('Search error:', err);
    } finally {
      setLoading(false);
    }
  };

  return { results, loading, query, search, setQuery };
};