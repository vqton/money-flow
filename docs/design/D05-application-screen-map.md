# D05 — Application Screen Map

## 1. Overall Application Sitemap

```mermaid
flowchart TD
    AUTH[AUTH-001: Đăng nhập] --> FIRM_DASH[FIRM-DASH-001: Tổng quan Văn phòng]
    AUTH --> ACC_DASH[ACC-DASH-001: Bàn làm việc Khách hàng]

    subgraph Firm Control Plane
        FIRM_DASH --> FIRM_CLI_LIST[FIRM-CLI-001: Danh sách Khách hàng]
        FIRM_CLI_LIST --> FIRM_CLI_DETAIL[FIRM-CLI-002: Chi tiết Khách hàng]
        FIRM_CLI_LIST --> FIRM_ONB[FIRM-ONB-001: Tiếp nhận Khách hàng mới]
        FIRM_DASH --> FIRM_OPS[FIRM-OPS-001: Sức khỏe CSDL & Sao lưu]
        FIRM_DASH --> FIRM_AUDIT[FIRM-AUD-001: Nhật ký Hệ thống]
        FIRM_DASH --> FIRM_SET[FIRM-SET-001: Cài đặt Văn phòng]
    end

    subgraph Client Accounting Plane
        ACC_DASH --> ACC_GL[Kế toán Tổng hợp]
        ACC_DASH --> ACC_CASH[Tiền mặt & Ngân hàng]
        ACC_DASH --> ACC_PUR[Mua hàng]
        ACC_DASH --> ACC_SAL[Bán hàng]
        ACC_DASH --> ACC_INV[Kho]
        ACC_DASH --> ACC_ARAP[Công nợ]
        ACC_DASH --> ACC_TAX[Thuế]
        ACC_DASH --> ACC_REP[Báo cáo Tài chính]
        ACC_DASH --> ACC_SET[Thiết lập & Danh mục]
        ACC_DASH --> ACC_DOC[Tài liệu & Nhật ký]
    end
```

## 2. Client Accounting Plane — Module Navigation Map

```mermaid
flowchart LR
    subgraph Kế toán Tổng hợp
        V_LIST[ACC-GL-001: Danh sách Chứng từ] --> V_FORM[ACC-GL-002: Lập/Sửa Chứng từ]
        V_LIST --> V_DET[ACC-GL-003: Chi tiết Chứng từ]
        GL_BOOK[ACC-GL-004: Sổ cái & Nhật ký chung]
        GL_TB[ACC-GL-005: Bảng cân đối tài khoản]
        GL_CLOSE[ACC-GL-006: Khóa sổ & Kết chuyển]
    end

    subgraph Mua hàng & Bán hàng
        P_LIST[ACC-PUR-001: Hóa đơn Mua hàng] --> P_FORM[ACC-PUR-002: Lập Hóa đơn Mua]
        P_RET[ACC-PUR-003: Trả lại hàng mua]
        S_LIST[ACC-SAL-001: Hóa đơn Bán hàng] --> S_FORM[ACC-SAL-002: Lập Hóa đơn Bán]
        S_RET[ACC-SAL-003: Hàng bán bị trả lại]
    end

    subgraph Kho
        I_TX[ACC-INV-001: Nhập/Xuất/Chuyển kho] --> I_FORM[ACC-INV-002: Phiếu Kho]
        I_CNT[ACC-INV-003: Kiểm kê & Điều chỉnh]
        I_VAL[ACC-INV-004: Tính giá Bình quân & Đối chiếu]
        I_CARD[ACC-INV-005: Thẻ kho & Tồn kho]
    end
```
