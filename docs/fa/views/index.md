# نمایش تاریخ شمسی در صفحه‌های لاراول

تاریخ شمسی را از هر نوع مقداری در قالب صفحه چاپ کنید.

```go
{{jdate .CreatedAt}}                 <!-- 5 دی 1405 -->
{{jdate "Y/m/d H:i" .CreatedAt}}     <!-- 1405/10/05 14:30 -->
{{jago .CreatedAt}}                  <!-- 3 دقیقه قبل -->
{{jwords "l jS F Y" .CreatedAt}}     <!-- شنبه پنجم دی یک هزار و چهارصد و پنج -->
{{jdate .CreatedAt | jdigits}}       <!-- ۵ دی ۱۴۰۵ -->
```

```rust
{{ order.created_at|jdate }}                  <!-- 5 دی 1405 -->
{{ order.created_at|jdate("Y/m/d H:i") }}     <!-- 1405/10/05 14:30 -->
{{ order.created_at|jago }}                   <!-- 3 دقیقه قبل -->
{{ order.created_at|jwords("l jS F Y") }}     <!-- شنبه پنجم دی یک هزار و چهارصد و پنج -->
{{ order.created_at|jdate|jdigits }}          <!-- ۵ دی ۱۴۰۵ -->
```

تاریخ خالی چیزی نشان نمی‌دهد.

<div class="note rust">

نما هر `JalaliDateTime` را به شکل متن آن می‌گیرد. پس اگر `JALALI_DATETIME_FORMAT` ثانیه یا سال نداشته باشد، فیلترها هم آن را نمی‌بینند.

