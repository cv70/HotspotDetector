import React from 'react';
import { Input, Select, Card } from 'antd';
import { useHotspots } from '../hooks/useHotspots';
import { useSearch } from '../hooks/useSearch';
import { topicApi, type Topic } from '../api';
import { HotspotCard } from '../components/HotspotCard';
import { formatNumber } from '../utils/format';

const { Option } = Select;

export const Hotspots: React.FC = () => {
  const { topics, loading, refetch } = useHotspots();
  const { results: searchResults, search } = useSearch<Topic>(
    (q: string) => topicApi.search({ query: q })
  );
  const [category, setCategory] = React.useState<string>('');
  const [searchQuery, setSearchQuery] = React.useState('');

  const displayedTopics = searchQuery ? searchResults : topics;

  return (
    <div>
      <h1>Hot Topics</h1>
      <Card style={{ marginBottom: 16 }}>
        <Input.Search
          placeholder="Search topics..."
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          onSearch={(v) => search(v)}
          style={{ width: 300 }}
        />
        <Select
          style={{ width: 200, marginLeft: 16 }}
          placeholder="Select category"
          allowClear
          onChange={(v) => setCategory(v as string)}
          value={category}
        >
          <Option value="tech">科技</Option>
          <Option value="finance">财经</Option>
          <Option value="entertainment">娱乐</Option>
          <Option value="sports">体育</Option>
        </Select>
      </Card>

      {loading ? (
        <p>Loading...</p>
      ) : (
        <div>
          {displayedTopics.map(topic => (
            <HotspotCard key={topic.id} topic={topic} />
          ))}
        </div>
      )}
    </div>
  );
};
