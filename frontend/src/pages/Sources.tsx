import React, { useEffect, useState } from 'react';
import { Table, Tag, Button, Space, Modal, Form, Input, Select } from 'antd';
import { sourceApi, type Source } from '../api';
import { SOURCE_TYPES } from '../utils/constants';

const { Option } = Select;

export const Sources: React.FC = () => {
  const [sources, setSources] = useState<Source[]>([]);
  const [loading, setLoading] = useState(false);
  const [modalVisible, setModalVisible] = useState(false);
  const [form] = Form.useForm();

  const fetchSources = async () => {
    setLoading(true);
    try {
      const res: any = await sourceApi.list();
      setSources(res.data || []);
    } catch (err) {
      console.error('Failed to fetch sources:', err);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    fetchSources();
  }, []);

  const handleStartCollection = async (id: string) => {
    try {
      await sourceApi.startCollection(id);
      fetchSources();
    } catch (err) {
      console.error('Failed to start collection:', err);
    }
  };

  const handleRegister = async (values: any) => {
    try {
      await sourceApi.register(values);
      setModalVisible(false);
      form.resetFields();
      fetchSources();
    } catch (err) {
      console.error('Failed to register source:', err);
    }
  };

  const columns = [
    {
      title: 'Name',
      dataIndex: 'name',
      key: 'name',
    },
    {
      title: 'Type',
      dataIndex: 'source_type',
      key: 'source_type',
      render: (type: string) => (
        <Tag>{SOURCE_TYPES[type as keyof typeof SOURCE_TYPES]?.label || type}</Tag>
      ),
    },
    {
      title: 'Status',
      dataIndex: 'status',
      key: 'status',
      render: (status: string) => {
        const color = status === 'active' ? 'green' : status === 'collecting' ? 'blue' : 'default';
        return <Tag color={color}>{status}</Tag>;
      },
    },
    {
      title: 'Last Collected',
      dataIndex: 'last_collected_at',
      key: 'last_collected_at',
      render: (date: string) => date ? new Date(date).toLocaleString() : 'Never',
    },
    {
      title: 'Actions',
      key: 'actions',
      render: (_: any, record: Source) => (
        <Space>
          <Button 
            type="primary" 
            size="small"
            onClick={() => handleStartCollection(record.id)}
            disabled={record.status === 'collecting'}
          >
            Collect
          </Button>
        </Space>
      ),
    },
  ];

  return (
    <div>
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 16 }}>
        <h1>Data Sources</h1>
        <Button type="primary" onClick={() => setModalVisible(true)}>
          Add Source
        </Button>
      </div>
      
      <Table
        columns={columns}
        dataSource={sources}
        loading={loading}
        rowKey="id"
        pagination={false}
      />

      <Modal
        title="Register New Source"
        open={modalVisible}
        onCancel={() => setModalVisible(false)}
        footer={null}
      >
        <Form
          form={form}
          layout="vertical"
          onFinish={handleRegister}
        >
          <Form.Item
            label="Source Name"
            name="name"
            rules={[{ required: true, message: 'Please enter source name' }]}
          >
            <Input placeholder="e.g. My Weibo Account" />
          </Form.Item>
          
          <Form.Item
            label="Source Type"
            name="source_type"
            rules={[{ required: true, message: 'Please select source type' }]}
          >
            <Select placeholder="Select type">
              <Option value="social">Social Media</Option>
              <Option value="qa">Q&A Community</Option>
              <Option value="video">Video Platform</Option>
              <Option value="news">News Source</Option>
            </Select>
          </Form.Item>

          <Form.Item>
            <Button type="primary" htmlType="submit" block>
              Register
            </Button>
          </Form.Item>
        </Form>
      </Modal>
    </div>
  );
};
