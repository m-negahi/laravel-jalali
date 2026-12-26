# تاریخ شمسی در لاراول PHP

تاریخ شمسی (جلالی) در برنامهٔ لاراول PHP: نصب پکیج و استفاده از آن در مدل، فرم، کوئری و Blade.

## نصب

```sh
composer require m-negahi/laravel-jalali
```

به PHP 8.1 یا جدیدتر و لاراول 10، 11، 12 یا 13 نیاز دارد. پکیج دیگری به برنامه اضافه نمی‌کند و لاراول خودش آن را پیدا می‌کند. درخواستی که تاریخی نشان نمی‌دهد، تقویم، زبان‌ها و تعطیلات پکیج را بار نمی‌کند.

## تاریخ شمسی در مدل

نوع را در castهای مدل بنویسید. همان نوع، accessor و mutator است و ستون‌های پایگاه داده همان تاریخ میلادی معمولی می‌مانند. [بیشتر دربارهٔ مدل‌ها](../models/)

```php
use Illuminate\Database\Eloquent\Model;
use Negahi\Jalali\JalaliDate;
use Negahi\Jalali\JalaliDateTime;

class User extends Model
{
    protected $fillable = ['name', 'birthday', 'paid_at'];

    protected $casts = [
        'birthday' => JalaliDate::class,    // DATE, may be NULL
        'paid_at' => JalaliDateTime::class, // TIMESTAMP
    ];
}
```

```php
$user = User::create([
    'name' => 'Sara',
    'birthday' => '۱۳۷۰/۰۵/۱۲', // stores 1991-08-03
    'paid_at' => jalali(),      // now
]);

$user->birthday->format('j F Y'); // 12 مرداد 1370
$user->birthday->age();

$user->update(['birthday' => $user->birthday->addYears(1)]); // stores 1992-08-03
```

## بررسی تاریخ در فرم

[همهٔ قانون‌ها](../validation/#rules) رقم‌های فارسی و لاتین را می‌خوانند.

```php
use Illuminate\Foundation\Http\FormRequest;
use Negahi\Jalali\JalaliRule;

class StoreBooking extends FormRequest
{
    public function rules(): array
    {
        return [
            'starts_on' => ['required', JalaliRule::date(), JalaliRule::todayOrAfter(), JalaliRule::workingDay()],
            'ends_on' => ['nullable', JalaliRule::date(), JalaliRule::afterOrEqual('starts_on')],
            'birthday' => ['required', JalaliRule::format('d/m/Y'), JalaliRule::minAge(18)->layout('d/m/Y')],

            // Each rule has a name too.
            'paid_at' => 'nullable|jalali_datetime|jalali_past',
        ];
    }
}
```

## کوئری یک ماه شمسی

ماه به یک بازهٔ میلادی تبدیل می‌شود، پس ایندکس ستون استفاده می‌شود. [بیشتر دربارهٔ کوئری‌ها](../queries/)

```php
use Negahi\Jalali\Period;

$mehr = Period::month(1405, 7);

$orders = Order::query()->tap($mehr->within('created_at'))->get();

// A column with a date cast works the same way
$shipped = Order::query()->tap($mehr->within('shipped_on'))->get();
```

## نمایش در Blade

```php
{{ jdate($order->created_at) }}                  <!-- 5 دی 1405 -->
{{ jdate($order->created_at, 'Y/m/d H:i') }}     <!-- 1405/10/05 14:30 -->
{{ jago($order->created_at) }}                   <!-- 3 دقیقه قبل -->
{{ jwords($order->created_at) }}                 <!-- شنبه پنجم دی یک هزار و چهارصد و پنج -->
{{ jdigits(jdate($order->created_at)) }}         <!-- ۵ دی ۱۴۰۵ -->
```

## تبدیل و قالب‌بندی

```php
use Negahi\Jalali\Jalali;

[$year, $month, $day] = Jalali::toJalali(2026, 12, 26);  // 1405, 10, 5

jalali(now())->date;              // the Jalali date of any Carbon
jalali(now())->format('Y/m/d');   // or its text
```

```php
use Negahi\Jalali\Jalali;

$moment->format('Y/m/d H:i');              // => 1405/10/05 14:30
$moment->format('l j F Y');                // => شنبه 5 دی 1405
$moment->format('%d %B %Y');               // => 05 دی 1405
$moment->formatWord('l jS F Y');           // => شنبه پنجم دی یک هزار و چهارصد و پنج
$moment->format('l jS F Y', 'en');         // => Saturday 5th Dey 1405
jdigits($moment->format('Y/m/d'));         // => ۱۴۰۵/۱۰/۰۵
Jalali::numberToWords(1250000);            // => یک میلیون و دویست و پنجاه هزار
```

تاریخ‌ها، تبدیل و قالب‌بندی در یک برنامهٔ PHP بدون لاراول هم کار می‌کنند. [بیشتر دربارهٔ تبدیل تاریخ](../convert/)

