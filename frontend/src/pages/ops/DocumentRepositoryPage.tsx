import { useRef, useState } from 'react';
import { Alert, Button, Card, Select, Space, Table, Tag, Typography, message } from 'antd';
import { DownloadOutlined, UploadOutlined } from '@ant-design/icons';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { documentsApi, type StoredDocumentDto } from '../../api/client';
import { getErrorMessage } from '../reporting/format';

function arrayBufferToBase64(buffer: ArrayBuffer): string {
  const bytes = new Uint8Array(buffer);
  let binary = '';
  for (let i = 0; i < bytes.byteLength; i += 1) {
    binary += String.fromCharCode(bytes[i]);
  }
  return btoa(binary);
}

export function DocumentRepositoryPage() {
  const queryClient = useQueryClient();
  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const [docType, setDocType] = useState<'INVOICE' | 'RECEIPT' | 'CONTRACT' | 'OTHER'>('INVOICE');

  const docsQuery = useQuery({
    queryKey: ['documents'],
    queryFn: documentsApi.list,
  });

  const uploadMutation = useMutation({
    mutationFn: (payload: {
      doc_type: 'INVOICE' | 'RECEIPT' | 'CONTRACT' | 'OTHER';
      file_name: string;
      content_type: string;
      content_base64: string;
    }) => documentsApi.upload(payload),
    onSuccess: (doc) => {
      void message.success(`Đã tải lên ${doc.file_name}`);
      void queryClient.invalidateQueries({ queryKey: ['documents'] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  return (
    <Card
      title={<Typography.Title level={4} style={{ margin: 0 }}>Kho Tài liệu</Typography.Title>}
      extra={
        <Space>
          <Select
            value={docType}
            onChange={setDocType}
            style={{ width: 150 }}
            options={[
              { value: 'INVOICE', label: 'Hóa đơn' },
              { value: 'RECEIPT', label: 'Phiếu thu/chi' },
              { value: 'CONTRACT', label: 'Hợp đồng' },
              { value: 'OTHER', label: 'Khác' },
            ]}
          />
          <input
            ref={fileInputRef}
            type="file"
            accept=".pdf,.xml,.png,.jpg,.jpeg,.xlsx"
            style={{ display: 'none' }}
            onChange={(e) => {
              const file = e.target.files?.[0];
              if (!file) return;
              if (file.size > 10 * 1024 * 1024) {
                void message.error('Tệp vượt quá giới hạn 10 MB');
                e.target.value = '';
                return;
              }
              void file
                .arrayBuffer()
                .then((buf) =>
                  uploadMutation.mutate({
                    doc_type: docType,
                    file_name: file.name,
                    content_type: file.type || 'application/octet-stream',
                    content_base64: arrayBufferToBase64(buf),
                  }),
                )
                .catch((err) => message.error(getErrorMessage(err)));
              e.target.value = '';
            }}
          />
          <Button
            type="primary"
            icon={<UploadOutlined />}
            loading={uploadMutation.isPending}
            onClick={() => fileInputRef.current?.click()}
          >
            Tải lên chứng từ
          </Button>
        </Space>
      }
    >
      {docsQuery.isError && (
        <Alert type="error" showIcon style={{ marginBottom: 16 }} message={getErrorMessage(docsQuery.error)} />
      )}
      <Table<StoredDocumentDto>
        rowKey="id"
        loading={docsQuery.isLoading}
        dataSource={docsQuery.data ?? []}
        locale={{ emptyText: 'Chưa có tài liệu đính kèm trong kỳ.' }}
        columns={[
          { title: 'Tên tệp', dataIndex: 'file_name' },
          {
            title: 'Loại',
            dataIndex: 'doc_type',
            width: 120,
            render: (t: string) => <Tag>{t}</Tag>,
          },
          {
            title: 'Kích thước',
            dataIndex: 'byte_size',
            width: 120,
            render: (b: number | null) => (b ? `${Math.ceil(b / 1024)} KB` : '—'),
          },
          {
            title: 'SHA-256',
            dataIndex: 'sha256_hex',
            width: 160,
            render: (h: string) => `${h.slice(0, 12)}...`,
          },
          {
            title: 'Thao tác',
            width: 130,
            render: (_, record) =>
              record.has_file ? (
                <Button
                  size="small"
                  icon={<DownloadOutlined />}
                  onClick={() => {
                    void documentsApi
                      .download(record.id, record.file_name)
                      .catch((err) => message.error(getErrorMessage(err)));
                  }}
                >
                  Tải xuống
                </Button>
              ) : (
                <Typography.Text type="secondary">Chỉ metadata</Typography.Text>
              ),
          },
        ]}
      />
    </Card>
  );
}
