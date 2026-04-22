import { useState, useEffect } from 'react';
import { topicApi, type Topic } from '../api';

export const useHotspots = () => {
  const [topics, setTopics] = useState<Topic[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const fetchHotspots = async (category?: string, limit = 10) => {
    setLoading(true);
    setError(null);
    try {
      const res: any = await topicApi.hotspots({ category, limit });
      setTopics(res.data || []);
    } catch (err) {
      setError('Failed to fetch hotspots');
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    fetchHotspots();
  }, []);

  return { topics, loading, error, refetch: fetchHotspots };
};