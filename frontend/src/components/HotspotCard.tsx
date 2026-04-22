import React from 'react';
import { Card, Tag, Progress } from 'antd';
import { type Topic } from '../types';
import { formatHotness, formatTime } from '../utils/format';

interface Props {
  topic: Topic;
}

export const HotspotCard: React.FC<Props> = ({ topic }) => {
  const hotnessPercent = Math.min(topic.hotness, 100);
  
  return (
    <Card
      hoverable
      style={{ marginBottom: 16 }}
      extra={<Tag color={topic.hotness > 80 ? 'red' : 'blue'}>{topic.status}</Tag>}
    >
      <h3>{topic.title}</h3>
      <p>{topic.description}</p>
      <Progress 
        percent={hotnessPercent} 
        strokeColor={topic.hotness > 80 ? '#ff4d4f' : '#1890ff'} 
      />
      <p>Hotness: {formatHotness(topic.hotness)}</p>
      <p>Sentiment: {topic.sentiment_score.toFixed(2)}</p>
      <p>Updated: {formatTime(topic.updated_at)}</p>
    </Card>
  );
};
