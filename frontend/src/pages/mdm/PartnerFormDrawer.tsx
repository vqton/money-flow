import { useEffect, useState } from 'react';
import { Alert, Button, Col, Drawer, Form, Input, InputNumber, Row, Space, Tabs, message } from 'antd';
import { SearchOutlined } from '@ant-design/icons';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import {
  mdmApi,
  type CreatePartnerRequest,
  type PartnerDto,
} from '../../api/client';
import { lookupVietQrBusiness } from '../../api/vietqr';
import { parseDecimalScaled } from '../gl/VoucherFormPage';

export interface PartnerFormDrawerProps {
  open: boolean;
  partnerType: 'CUSTOMER' | 'SUPPLIER';
  editingPartner: PartnerDto | null;
  existingPartners: PartnerDto[];
  onClose: () => void;
}

export interface PartnerFormContentProps {
  partnerType: 'CUSTOMER' | 'SUPPLIER';
  editingPartner: PartnerDto | null;
  existingPartners: PartnerDto[];
  onClose: () => void;
}

export function PartnerFormContent({
  partnerType,
  editingPartner,
  existingPartners,
  onClose,
}: PartnerFormContentProps) {
  const queryClient = useQueryClient();
  const [form] = Form.useForm<CreatePartnerRequest>();
  const [lookupLoading, setLookupLoading] = useState(false);
  const [lookupStatus, setLookupStatus] = useState<{
    type: 'success' | 'warning';
    text: string;
  } | null>(null);

  const isCustomer = partnerType === 'CUSTOMER';
  const isEdit = editingPartner !== null;

  useEffect(() => {
    setLookupStatus(null);
    if (editingPartner) {
      form.setFieldsValue({
        code: editingPartner.code,
        tax_code: editingPartner.tax_code ?? '',
        name: editingPartner.name,
        short_name: editingPartner.short_name ?? '',
        province: editingPartner.province ?? '',
        ward_street: editingPartner.ward_street ?? '',
        partner_group: editingPartner.partner_group ?? '',
        payment_term_days: editingPartner.payment_term_days ?? 0,
        credit_limit: editingPartner.credit_limit ?? '0',
        bank_account: editingPartner.bank_account ?? '',
        bank_name: editingPartner.bank_name ?? '',
        bank_branch: editingPartner.bank_branch ?? '',
        contact_name: editingPartner.contact_name ?? '',
        contact_title: editingPartner.contact_title ?? '',
        phone: editingPartner.phone ?? '',
        email: editingPartner.email ?? '',
        notes: editingPartner.notes ?? '',
      });
    } else {
      form.resetFields();
      form.setFieldsValue({ payment_term_days: 0, credit_limit: '0' });
    }
  }, [editingPartner, partnerType, form]);

  const saveMutation = useMutation({
    mutationFn: (values: CreatePartnerRequest) => {
      if (isEdit && editingPartner) {
        return isCustomer
          ? mdmApi.updateCustomer(editingPartner.id, values)
          : mdmApi.updateSupplier(editingPartner.id, values);
      }
      return isCustomer ? mdmApi.createCustomer(values) : mdmApi.createSupplier(values);
    },
    onSuccess: async () => {
      await Promise.all([
        queryClient.invalidateQueries({
          queryKey: ['mdm', isCustomer ? 'customers' : 'suppliers'],
        }),
        queryClient.invalidateQueries({ queryKey: ['treasury', 'ar-ap-summary'] }),
      ]);
      void message.success(
        isEdit
          ? isCustomer
            ? 'Đã cập nhật khách hàng (TK 131)'
            : 'Đã cập nhật nhà cung cấp (TK 331)'
          : isCustomer
            ? 'Đã thêm khách hàng (TK 131)'
            : 'Đã thêm nhà cung cấp (TK 331)',
      );
      onClose();
    },
    onError: (err: Error) => void message.error(err.message),
  });

  const handleVietQrLookup = async () => {
    const rawMst = String(form.getFieldValue('tax_code') ?? '').trim();
    setLookupLoading(true);
    setLookupStatus(null);
    try {
      const info = await lookupVietQrBusiness(rawMst);
      form.setFieldsValue({
        tax_code: info.taxCode,
        name: info.name,
        short_name: info.shortName,
        province: info.province,
        ward_street: info.wardStreet,
      });
      setLookupStatus({
        type: 'success',
        text: `Đã lấy thông tin từ VietQR: ${info.name}`,
      });
    } catch (err) {
      setLookupStatus({
        type: 'warning',
        text: err instanceof Error ? err.message : 'Không tra cứu được MST từ VietQR.',
      });
    } finally {
      setLookupLoading(false);
    }
  };

  const handleFinish = (values: CreatePartnerRequest) => {
    const trimmedCode = values.code.trim();
    const duplicate = existingPartners.some(
      (p) =>
        p.id !== editingPartner?.id && p.code.toLowerCase() === trimmedCode.toLowerCase(),
    );
    if (duplicate) {
      void message.error(`Mã "${trimmedCode}" đã tồn tại`);
      return;
    }
    const rawLimit = String(values.credit_limit ?? '0').trim() || '0';
    const scaledLimit = parseDecimalScaled(rawLimit);
    if (scaledLimit === null) {
      void message.error('Hạn mức nợ tối đa phải là số thập phân không âm hợp lệ');
      return;
    }
    saveMutation.mutate({
      ...values,
      code: trimmedCode,
      name: values.name.trim(),
      tax_code: values.tax_code?.trim() || null,
      credit_limit: rawLimit,
      payment_term_days: Number(values.payment_term_days ?? 0),
    });
  };

  return (
    <Form
      form={form}
      layout="vertical"
      initialValues={
        editingPartner
          ? {
              ...editingPartner,
              tax_code: editingPartner.tax_code ?? '',
              credit_limit: editingPartner.credit_limit ?? '0',
              payment_term_days: editingPartner.payment_term_days ?? 0,
            }
          : { payment_term_days: 0, credit_limit: '0' }
      }
      onFinish={handleFinish}
    >
      {saveMutation.isError && (
        <Alert
          type="error"
          showIcon
          style={{ marginBottom: 12 }}
          message={(saveMutation.error as Error).message}
        />
      )}

      <Tabs
        items={[
          {
            key: 'general',
            label: '1. Thông tin chung',
            forceRender: true,
            children: (
              <>
                <Form.Item label="Mã số thuế (10 hoặc 13 chữ số)">
                  <Space.Compact style={{ width: '100%' }}>
                    <Form.Item name="tax_code" noStyle>
                      <Input placeholder="VD: 0316794479" />
                    </Form.Item>
                    <Button
                      icon={<SearchOutlined />}
                      loading={lookupLoading}
                      onClick={() => void handleVietQrLookup()}
                    >
                      Tra cứu MST (VietQR)
                    </Button>
                  </Space.Compact>
                </Form.Item>

                {lookupStatus && (
                  <Alert
                    type={lookupStatus.type}
                    showIcon
                    style={{ marginBottom: 12 }}
                    message={lookupStatus.text}
                  />
                )}

                <Row gutter={12}>
                  <Col xs={24} sm={12}>
                    <Form.Item
                      name="code"
                      label="Mã đối tượng"
                      rules={[{ required: true, max: 32 }]}
                    >
                      <Input
                        maxLength={32}
                        placeholder={isCustomer ? 'VD: KH-001' : 'VD: NCC-001'}
                      />
                    </Form.Item>
                  </Col>
                  <Col xs={24} sm={12}>
                    <Form.Item name="short_name" label="Tên viết tắt">
                      <Input maxLength={120} placeholder="VD: CASSO" />
                    </Form.Item>
                  </Col>
                </Row>

                <Form.Item name="name" label="Tên đối tượng" rules={[{ required: true }]}>
                  <Input placeholder="Tên doanh nghiệp hoặc cá nhân" />
                </Form.Item>

                <Form.Item name="province" label="Tỉnh / Thành phố (Cấp 1)">
                  <Input maxLength={120} placeholder="VD: Thành phố Hồ Chí Minh" />
                </Form.Item>

                <Form.Item name="ward_street" label="Phường/Xã, Đường, Số nhà (Cấp 2)">
                  <Input maxLength={255} placeholder="VD: Số 123 Lê Lợi, Phường Bến Nghé..." />
                </Form.Item>

                <Form.Item name="partner_group" label="Nhóm đối tượng">
                  <Input maxLength={64} placeholder="VD: Doanh nghiệp, Đại lý, Cá nhân" />
                </Form.Item>
              </>
            ),
          },
          {
            key: 'debt-bank',
            label: '2. Công nợ & Ngân hàng',
            forceRender: true,
            children: (
              <>
                <Row gutter={12}>
                  <Col xs={24} sm={12}>
                    <Form.Item name="payment_term_days" label="Số ngày được nợ (hạn TT)">
                      <InputNumber min={0} max={3650} precision={0} style={{ width: '100%' }} />
                    </Form.Item>
                  </Col>
                  <Col xs={24} sm={12}>
                    <Form.Item name="credit_limit" label="Hạn mức nợ tối đa (VND)">
                      <InputNumber stringMode style={{ width: '100%' }} placeholder="0" />
                    </Form.Item>
                  </Col>
                </Row>
                <Form.Item name="bank_account" label="Số tài khoản ngân hàng">
                  <Input maxLength={64} placeholder="VD: 001100123456" />
                </Form.Item>
                <Row gutter={12}>
                  <Col xs={24} sm={12}>
                    <Form.Item name="bank_name" label="Tên ngân hàng">
                      <Input maxLength={120} placeholder="VD: Vietcombank" />
                    </Form.Item>
                  </Col>
                  <Col xs={24} sm={12}>
                    <Form.Item name="bank_branch" label="Chi nhánh">
                      <Input maxLength={120} placeholder="VD: CN TP.HCM" />
                    </Form.Item>
                  </Col>
                </Row>
              </>
            ),
          },
          {
            key: 'contact',
            label: '3. Liên hệ & HĐĐT',
            forceRender: true,
            children: (
              <>
                <Row gutter={12}>
                  <Col xs={24} sm={12}>
                    <Form.Item name="contact_name" label="Người liên hệ">
                      <Input maxLength={120} placeholder="Họ và tên" />
                    </Form.Item>
                  </Col>
                  <Col xs={24} sm={12}>
                    <Form.Item name="contact_title" label="Chức vụ">
                      <Input maxLength={120} placeholder="Kế toán trưởng / Giám đốc" />
                    </Form.Item>
                  </Col>
                </Row>
                <Row gutter={12}>
                  <Col xs={24} sm={12}>
                    <Form.Item name="phone" label="Điện thoại">
                      <Input maxLength={32} placeholder="0901234567" />
                    </Form.Item>
                  </Col>
                  <Col xs={24} sm={12}>
                    <Form.Item name="email" label="Email nhận HĐĐT">
                      <Input maxLength={120} placeholder="ketoan@company.vn" />
                    </Form.Item>
                  </Col>
                </Row>
                <Form.Item name="notes" label="Ghi chú">
                  <Input.TextArea rows={3} placeholder="Ghi chú nội bộ..." />
                </Form.Item>
              </>
            ),
          },
        ]}
      />

      <Space style={{ width: '100%', justifyContent: 'flex-end', marginTop: 8 }}>
        <Button onClick={onClose}>Hủy</Button>
        <Button type="primary" htmlType="submit" loading={saveMutation.isPending}>
          {isEdit
            ? 'Cập nhật đối tượng'
            : isCustomer
              ? 'Lưu khách hàng'
              : 'Lưu nhà cung cấp'}
        </Button>
      </Space>
    </Form>
  );
}

export function PartnerFormDrawer({
  open,
  partnerType,
  editingPartner,
  existingPartners,
  onClose,
}: PartnerFormDrawerProps) {
  const isCustomer = partnerType === 'CUSTOMER';
  const title = editingPartner
    ? isCustomer
      ? `Sửa Khách hàng — ${editingPartner.code}`
      : `Sửa Nhà cung cấp — ${editingPartner.code}`
    : isCustomer
      ? 'Thêm Khách hàng (TK 131)'
      : 'Thêm Nhà cung cấp (TK 331)';

  return (
    <Drawer title={title} open={open} onClose={onClose} width={600} destroyOnClose>
      <PartnerFormContent
        partnerType={partnerType}
        editingPartner={editingPartner}
        existingPartners={existingPartners}
        onClose={onClose}
      />
    </Drawer>
  );
}
