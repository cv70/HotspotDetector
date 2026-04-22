import React from 'react';
import { Table, Tag, Button } from 'antd';
import { useAlerts } from '../hooks/useAlerts';
import { type Alert } from '../types';
import { ALERT_LEVELS } from '../utils/constants';

export const Alerts: React.FC = () => {
  const { alerts, loading, refetch } = useAlerts();

  const columns = [
    {
      title: 'Topic ID',
      dataIndex: 'topic_id',
      key: 'topic_id',
    },
    {
      title: 'Level',
      dataIndex: 'level',
      key: 'level',
      render: (level: string) => (
        <Tag color={ALERT_LEVELS[level as keyof typeof ALERT_LEVELS]?.color}>
          {ALERT_LEVELS[level as keyof typeof ALERT_LEVELS]?.label}
        </Tag>
      ),
    },
    {
      title: 'Status',
      dataIndex: 'status',
      key: 'status',
      render: (status: string) => <Tag>{status}</Tag>,
    },
    {
      title: 'Triggered At',
      dataIndex: 'triggered_at',
      key: 'triggered_at',
      render: (date: string) => new Date(date).toLocaleString(),
    },
    {
      title: 'Actions',
      key: 'actions',
      render: () => (
        <Button type="link" size="small">
          View
        </Button>
      ),
    },
  ];

  return (
    <div>
      <h1>Alerts</h1>
      <Button onClick={refetch} style={{ marginBottom: 16 }}>Refresh</Button>
      <Table
        columns={columns}
        dataSource={alerts}
        loading={loading}
        rowKey="id"
        pagination={{ pageSize: 20 }}
      />
    </div>
  );
};
