import { useState } from 'react';
import {
  Alert,
  Button,
  Card,
  Descriptions,
  Input,
  Modal,
  Space,
  Tag,
  Typography,
  message,
} from 'antd';
import { useMutation } from '@tanstack/react-query';
import {
  opsApi,
  type BackupManifestDto,
  type BackupVerifyResultDto,
  type ClientBackupBundleDto,
} from '../../api/client';
import { getErrorMessage } from '../reporting/format';

export interface DbHealthPageProps {
  isSystemAdmin?: boolean;
  activeCompanyId?: string | null;
}

function downloadJsonBundle(bundle: ClientBackupBundleDto) {
  const json = JSON.stringify(bundle, null, 2);
  const blob = new Blob([json], { type: 'application/json;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  const stamp = bundle.manifest.created_at.replace(/[:.]/g, '-');
  a.href = url;
  a.download = `backup_${bundle.manifest.company_id}_${stamp}.json`;
  document.body.appendChild(a);
  a.click();
  a.remove();
  URL.revokeObjectURL(url);
}

export function DbHealthPage({ isSystemAdmin = false, activeCompanyId = null }: DbHealthPageProps) {
  const [bundleText, setBundleText] = useState('');
  const [lastManifest, setLastManifest] = useState<BackupManifestDto | null>(null);
  const [verifyResult, setVerifyResult] = useState<BackupVerifyResultDto | null>(null);
  const [restoreModalOpen, setRestoreModalOpen] = useState(false);
  const [confirmMst, setConfirmMst] = useState('');

  const exportMutation = useMutation({
    mutationFn: () => opsApi.exportBackup(),
    onSuccess: (bundle) => {
      setLastManifest(bundle.manifest);
      setBundleText(JSON.stringify(bundle, null, 2));
      setVerifyResult(null);
      downloadJsonBundle(bundle);
      void message.success(`Đã xuất bản sao lưu MST ${bundle.manifest.company_id}`);
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const verifyMutation = useMutation({
    mutationFn: (bundle: ClientBackupBundleDto) => opsApi.verifyBackup(bundle),
    onSuccess: (res) => {
      setVerifyResult(res);
      if (res.valid) {
        void message.success('Bản sao lưu hợp lệ (SHA-256 khớp)');
      } else {
        void message.error('Kiểm tra SHA-256 thất bại');
      }
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const restoreMutation = useMutation({
    mutationFn: (bundle: ClientBackupBundleDto) => opsApi.restoreBackup(bundle),
    onSuccess: (res) => {
      setRestoreModalOpen(false);
      setConfirmMst('');
      const totalRows = Object.values(res.restored_counts ?? {}).reduce((sum, n) => sum + n, 0);
      void message.success(`Đã khôi phục ${totalRows} bản ghi cho MST ${res.company_id}`);
    },
    onError: (err) => void message.error(getErrorMessage(err)),
  });

  const parseBundle = (): ClientBackupBundleDto | null => {
    try {
      const parsed = JSON.parse(bundleText) as ClientBackupBundleDto;
      if (!parsed || typeof parsed !== 'object' || !parsed.manifest || !parsed.data) {
        void message.error('Định dạng JSON bản sao lưu không hợp lệ');
        return null;
      }
      return parsed;
    } catch {
      void message.error('Không thể phân tích JSON bản sao lưu');
      return null;
    }
  };

  return (
    <Card
      title={
        <Space wrap size="small">
          <Typography.Title level={4} style={{ margin: 0 }}>
            Sao lưu &amp; Khôi phục dữ liệu khách hàng
          </Typography.Title>
          {activeCompanyId && <Tag color="blue">MST: {activeCompanyId}</Tag>}
        </Space>
      }
      styles={{
        header: { flexWrap: 'wrap', gap: 8, paddingTop: 12, paddingBottom: 12 },
        title: { flex: '1 1 auto', overflow: 'visible', whiteSpace: 'normal' },
      }}
    >
      {!isSystemAdmin ? (
        <Alert
          type="warning"
          showIcon
          message="Chỉ Quản trị viên hệ thống mới có quyền sao lưu & khôi phục dữ liệu khách hàng."
        />
      ) : (
        <Space direction="vertical" style={{ width: '100%' }} size="middle">
          {!activeCompanyId && (
            <Alert
              type="info"
              showIcon
              message="Vui lòng chọn một doanh nghiệp khách hàng trên thanh tiêu đề để sao lưu hoặc khôi phục."
            />
          )}

          <Space wrap>
            <Button
              type="primary"
              disabled={!activeCompanyId}
              loading={exportMutation.isPending}
              onClick={() => exportMutation.mutate()}
            >
              Sao lưu dữ liệu khách hàng (JSON)
            </Button>
            <Button
              disabled={!bundleText.trim()}
              loading={verifyMutation.isPending}
              onClick={() => {
                const parsed = parseBundle();
                if (parsed) verifyMutation.mutate(parsed);
              }}
            >
              Kiểm tra toàn vẹn SHA-256
            </Button>
            <Button
              danger
              disabled={!activeCompanyId || !bundleText.trim()}
              onClick={() => {
                setConfirmMst('');
                setRestoreModalOpen(true);
              }}
            >
              Khôi phục từ bản sao lưu
            </Button>
          </Space>

          {exportMutation.isError && (
            <Alert type="error" showIcon message={getErrorMessage(exportMutation.error)} />
          )}
          {verifyMutation.isError && (
            <Alert type="error" showIcon message={getErrorMessage(verifyMutation.error)} />
          )}
          {restoreMutation.isError && (
            <Alert type="error" showIcon message={getErrorMessage(restoreMutation.error)} />
          )}

          {lastManifest && (
            <Descriptions bordered size="small" column={2} title="Thông tin bản sao lưu gần nhất">
              <Descriptions.Item label="MST">{lastManifest.company_id}</Descriptions.Item>
              <Descriptions.Item label="Chế độ kế toán">{lastManifest.regime_code}</Descriptions.Item>
              <Descriptions.Item label="Thời điểm">{lastManifest.created_at}</Descriptions.Item>
              <Descriptions.Item label="Người tạo">#{lastManifest.created_by}</Descriptions.Item>
              <Descriptions.Item label="SHA-256" span={2}>
                <Typography.Text code copyable>
                  {lastManifest.sha256_checksum}
                </Typography.Text>
              </Descriptions.Item>
            </Descriptions>
          )}

          {verifyResult && (
            <Alert
              type={verifyResult.valid ? 'success' : 'error'}
              showIcon
              message={
                verifyResult.valid
                  ? `Hợp lệ — MST ${verifyResult.company_id}`
                  : 'Không hợp lệ: SHA-256 hoặc số lượng bản ghi không khớp'
              }
              description={`Kỳ vọng: ${verifyResult.expected_sha256} · Tính toán: ${verifyResult.computed_sha256}`}
            />
          )}

          <div>
            <Typography.Text strong style={{ display: 'block', marginBottom: 8 }}>
              Nạp tệp JSON sao lưu để kiểm tra SHA-256 hoặc khôi phục:
            </Typography.Text>
            <input
              type="file"
              accept=".json,application/json"
              style={{ marginBottom: 8 }}
              onChange={(e) => {
                const file = e.target.files?.[0];
                if (!file) return;
                void file.text().then((txt) => {
                  setBundleText(txt);
                  setVerifyResult(null);
                });
              }}
            />
            <Input.TextArea
              rows={6}
              value={bundleText}
              onChange={(e) => {
                setBundleText(e.target.value);
                setVerifyResult(null);
              }}
              placeholder="Dán nội dung JSON bản sao lưu hoặc chọn tệp ở trên..."
            />
          </div>
        </Space>
      )}

      <Modal
        title={`Xác nhận khôi phục dữ liệu MST ${activeCompanyId ?? ''}`}
        open={restoreModalOpen}
        onCancel={() => setRestoreModalOpen(false)}
        okText="Khôi phục"
        okButtonProps={{
          danger: true,
          disabled: !activeCompanyId || confirmMst.trim() !== activeCompanyId,
        }}
        confirmLoading={restoreMutation.isPending}
        onOk={() => {
          const parsed = parseBundle();
          if (parsed) restoreMutation.mutate(parsed);
        }}
      >
        <Typography.Paragraph>
          Thao tác chỉ cho phép khi CSDL khách hàng đích đang trống và MST khớp bản sao lưu. Nhập chính xác MST{' '}
          <strong>{activeCompanyId}</strong> để xác nhận:
        </Typography.Paragraph>
        <Input value={confirmMst} onChange={(e) => setConfirmMst(e.target.value)} placeholder={activeCompanyId ?? ''} />
      </Modal>
    </Card>
  );
}
