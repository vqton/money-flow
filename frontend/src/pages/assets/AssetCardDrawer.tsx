import { useEffect } from 'react';
import {
  Alert,
  Button,
  Descriptions,
  Divider,
  Drawer,
  Form,
  Input,
  Skeleton,
  Space,
  Switch,
  Table,
  Tag,
  Typography,
  message,
} from 'antd';
import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import {
  assetsApi,
  type DepreciationScheduleLineDto,
  type PatchFixedAssetRequest,
} from '../../api/client';
import { formatVnd, getErrorMessage } from '../reporting/format';

export function AssetCardContent({ assetId }: { assetId: number }) {
  const queryClient = useQueryClient();
  const [form] = Form.useForm<{ name: string; expense_account: string; is_active: boolean }>();

  const detailQuery = useQuery({
    queryKey: ['fixed-assets', 'detail', assetId],
    queryFn: () => assetsApi.getFixedAssetDetail(assetId),
  });

  useEffect(() => {
    if (detailQuery.data?.asset) {
      const a = detailQuery.data.asset;
      form.setFieldsValue({
        name: a.name,
        expense_account: a.expense_account,
        is_active: a.is_active,
      });
    }
  }, [detailQuery.data, form]);

  const updateMutation = useMutation({
    mutationFn: (payload: PatchFixedAssetRequest) =>
      assetsApi.updateFixedAsset(assetId, payload),
    onSuccess: async () => {
      void message.success('Đã cập nhật thông tin Thẻ TSCĐ');
      await queryClient.invalidateQueries({ queryKey: ['fixed-assets'] });
      await queryClient.invalidateQueries({ queryKey: ['fixed-assets', 'detail', assetId] });
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const detail = detailQuery.data;
  const asset = detail?.asset;
  const isDisposed = Boolean(detail?.disposal);

  return (
    <>
      {detailQuery.isError && (
        <Alert type="error" showIcon message={getErrorMessage(detailQuery.error)} />
      )}
      {detailQuery.isLoading && !asset && <Skeleton active />}

      {asset && (
        <Space direction="vertical" size={16} style={{ width: '100%' }}>
          {isDisposed && detail?.disposal && (
            <Alert
              type="warning"
              showIcon
              message={`Tài sản đã ghi giảm / thanh lý ngày ${detail.disposal.disposal_date}`}
              description={`Lý do: ${detail.disposal.reason} · Chứng từ #${detail.disposal.voucher_id}`}
            />
          )}

          <Descriptions bordered size="small" column={2}>
            <Descriptions.Item label="Mã TSCĐ">{asset.code}</Descriptions.Item>
            <Descriptions.Item label="Trạng thái">
              {isDisposed ? (
                <Tag color="red">Đã ghi giảm</Tag>
              ) : asset.is_active ? (
                <Tag color="green">Đang khấu hao</Tag>
              ) : (
                <Tag>Ngừng sử dụng</Tag>
              )}
            </Descriptions.Item>
            <Descriptions.Item label="Nguyên giá">{formatVnd(asset.original_cost)}</Descriptions.Item>
            <Descriptions.Item label="Hao mòn lũy kế">
              {formatVnd(asset.accumulated_depreciation)}
            </Descriptions.Item>
            <Descriptions.Item label="Giá trị còn lại">
              <Typography.Text strong>{formatVnd(asset.remaining_nbv)}</Typography.Text>
            </Descriptions.Item>
            <Descriptions.Item label="Thời gian KH">
              {asset.useful_life_months} tháng (từ {asset.start_date})
            </Descriptions.Item>
            <Descriptions.Item label="TK Nguyên giá">{asset.asset_account}</Descriptions.Item>
            <Descriptions.Item label="TK Hao mòn">{asset.accum_account}</Descriptions.Item>
          </Descriptions>

          <Divider orientation="left" style={{ margin: '8px 0' }}>
            Cập nhật thông tin quản trị
          </Divider>

          <Form
            form={form}
            layout="vertical"
            disabled={isDisposed}
            onFinish={(vals) =>
              updateMutation.mutate({
                name: vals.name.trim(),
                expense_account: vals.expense_account.trim(),
                is_active: vals.is_active,
              })
            }
          >
            <Form.Item name="name" label="Tên tài sản cố định" rules={[{ required: true }]}>
              <Input />
            </Form.Item>
            <Space size={16} align="start" wrap>
              <Form.Item
                name="expense_account"
                label="TK Chi phí khấu hao"
                rules={[{ required: true }]}
              >
                <Input style={{ width: 160 }} placeholder="642 / 641 / 627" />
              </Form.Item>
              <Form.Item name="is_active" label="Đang trích khấu hao" valuePropName="checked">
                <Switch />
              </Form.Item>
            </Space>
            <div>
              <Button type="primary" htmlType="submit" loading={updateMutation.isPending}>
                Lưu thay đổi Thẻ TSCĐ
              </Button>
            </div>
          </Form>

          <Divider orientation="left" style={{ margin: '8px 0' }}>
            Lịch sử khấu hao theo kỳ
          </Divider>

          <Table<DepreciationScheduleLineDto>
            rowKey="id"
            size="small"
            loading={detailQuery.isLoading}
            pagination={false}
            dataSource={detail?.depreciation_history ?? []}
            locale={{ emptyText: 'Chưa phát sinh kỳ khấu hao trên hệ thống.' }}
            columns={[
              { title: 'Kỳ', dataIndex: 'period_code', width: 90 },
              { title: 'TK CP', dataIndex: 'expense_account', width: 75 },
              {
                title: 'HM đầu kỳ',
                dataIndex: 'opening_accumulated',
                align: 'right',
                render: (v: string) => formatVnd(v),
              },
              {
                title: 'KH trong kỳ',
                dataIndex: 'depreciation_amount',
                align: 'right',
                render: (v: string) => formatVnd(v),
              },
              {
                title: 'HM cuối kỳ',
                dataIndex: 'closing_accumulated',
                align: 'right',
                render: (v: string) => formatVnd(v),
              },
              {
                title: 'GT còn lại',
                dataIndex: 'remaining_nbv',
                align: 'right',
                render: (v: string) => formatVnd(v),
              },
              {
                title: 'Chứng từ',
                dataIndex: 'voucher_number',
                width: 110,
                render: (v: string | null, row) => v ?? (row.voucher_id ? `#${row.voucher_id}` : '—'),
              },
            ]}
          />
        </Space>
      )}
    </>
  );
}

export function AssetCardDrawer({
  assetId,
  onClose,
}: {
  assetId: number | null;
  onClose: () => void;
}) {
  return (
    <Drawer
      title="Thẻ Tài sản cố định"
      open={assetId !== null}
      onClose={onClose}
      width={720}
      destroyOnHidden
    >
      {assetId !== null && <AssetCardContent assetId={assetId} />}
    </Drawer>
  );
}
