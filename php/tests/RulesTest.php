<?php

namespace Negahi\Jalali\Tests;

use Carbon\Carbon;
use Illuminate\Support\Facades\Validator;
use InvalidArgumentException;
use Negahi\Jalali\JalaliDate;
use Negahi\Jalali\JalaliDateTime;
use Negahi\Jalali\JalaliRule;
use PHPUnit\Framework\Attributes\DataProvider;

final class RulesTest extends TestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        $this->travelToJalali('1405-10-05 14:00');
    }

    private static function message(mixed $value, mixed $rule, array $data = [], array $messages = []): ?string
    {
        return Validator::make(['on' => $value] + $data, ['on' => $rule], $messages)->errors()->first('on') ?: null;
    }

    #[DataProvider('rules')]
    public function test_rules_pass_and_fail(callable $rule, string $text, array $pass, array $fail): void
    {
        foreach ([[$rule()], $text] as $rules) {
            foreach ($pass as $value) {
                $this->assertNull(self::message($value, $rules), $value);
            }
            foreach ($fail as $value) {
                $this->assertNotNull(self::message($value, $rules), $value);
            }
        }
    }

    public static function rules(): array
    {
        $new = fn (): JalaliDate => self::d(1405, 1, 1);

        return [
            'date' => [JalaliRule::date(...), 'jalali_date', ['1405/10/05', '۱۴۰۳-۱۲-۳۰', '5 دی 1405', ''], ['1404-12-30', '1405-10-05 14:30', '2026-12-26', 'x']],
            'datetime' => [JalaliRule::dateTime(...), 'jalali_datetime', ['1405/10/05 14:30', '1405-10-05T14:30:00Z'], ['1405/10/05', '1405/10/05 25:00']],
            'format' => [fn () => JalaliRule::format('d/m/Y', 'Y/m'), 'jalali_format:d/m/Y,Y/m', ['05/10/1405', '1405/10'], ['1405-10-05', '31/07/1405']],
            'after' => [fn () => JalaliRule::after($new()), 'jalali_after:1405/01/01', ['1405/01/02'], ['1405/01/01', '1404/12/29', 'x']],
            // A date and a moment on that day are the same day.
            'after a moment' => [fn () => JalaliRule::after($new()->at(9)), 'jalali_after:1405/01/01 09:00', ['1405/01/01 09:01', '1405/01/02'], ['1405/01/01 09:00', '1405/01/01']],
            'after or equal' => [fn () => JalaliRule::afterOrEqual('1405/01/01'), 'jalali_after_or_equal:۱۴۰۵/۰۱/۰۱', ['1405/01/01', '1405/01/01 00:00'], ['1404/12/29']],
            'before' => [fn () => JalaliRule::before(Carbon::parse('2026-03-21')), 'jalali_before:1405-01-01', ['1404/12/29'], ['1405/01/01']],
            'before or equal' => [fn () => JalaliRule::beforeOrEqual($new()), 'jalali_before_or_equal:1405-01-01', ['1405/01/01'], ['1405/01/02']],
            'equal' => [fn () => JalaliRule::equal($new()), 'jalali_equal:1405-01-01', ['1405/1/1', '۱ فروردین ۱۴۰۵'], ['1405/01/02']],
            'not equal' => [fn () => JalaliRule::notEqual($new()), 'jalali_not_equal:1405-01-01', ['1405/01/02'], ['1405/01/01']],
            'between' => [fn () => JalaliRule::between($new(), '1405/01/13'), 'jalali_between:1405/01/01,1405/01/13', ['1405/01/01', '1405/01/13 23:59'], ['1404/12/29', '1405/01/14']],
            'after today' => [JalaliRule::afterToday(...), 'jalali_after_today', ['1405/10/06'], ['1405/10/05', '1405/10/05 23:00']],
            'today or after' => [JalaliRule::todayOrAfter(...), 'jalali_today_or_after', ['1405/10/05', '1405/10/05 01:00'], ['1405/10/04']],
            'before today' => [JalaliRule::beforeToday(...), 'jalali_before_today', ['1405/10/04'], ['1405/10/05']],
            'today or before' => [JalaliRule::todayOrBefore(...), 'jalali_today_or_before', ['1405/10/05'], ['1405/10/06']],
            'future' => [JalaliRule::future(...), 'jalali_future', ['1405/10/05 14:01', '1405/10/06'], ['1405/10/05 13:59', '1405/10/05']],
            'past' => [JalaliRule::past(...), 'jalali_past', ['1405/10/05 13:59', '1405/10/04'], ['1405/10/05 14:01', '1405/10/05']],
            'working day' => [JalaliRule::workingDay(...), 'jalali_working_day', ['1405/10/05', '1405/10/09'], ['1405/10/10', '1405/10/11', '1405/10/16']],
            'min age' => [fn () => JalaliRule::minAge(18), 'jalali_min_age:18', ['1387/10/05'], ['1387/10/06']],
            'max age' => [fn () => JalaliRule::maxAge(18), 'jalali_max_age:18', ['1386/10/06', '1405/10/05'], ['1386/10/05', '1405/10/06']],
        ];
    }

    public function test_every_named_rule_has_a_case(): void
    {
        $tested = array_unique(array_map(fn (array $case): string => explode(':', $case[1])[0], self::rules()));
        $this->assertEqualsCanonicalizing(array_keys(JalaliRule::NAMES), array_values($tested));
    }

    public function test_leap_days(): void
    {
        foreach ([
            ['1403-12-30', JalaliRule::todayOrAfter(), ['1403/12/30', '1404/01/01'], ['1403/12/29', '1404/12/30']],
            // Someone born on 30 Esfand turns 18 on 29 Esfand of a year without that day.
            ['1405-12-28', JalaliRule::minAge(18), ['1387/12/28'], ['1387/12/29', '1387/12/30']],
            ['1405-12-29', JalaliRule::minAge(18), ['1387/12/29', '1387/12/30'], ['1388/01/01']],
            ['1403-12-29', JalaliRule::minAge(4), ['1399/12/29'], ['1399/12/30']],
            ['1403-12-30', JalaliRule::minAge(4), ['1399/12/30'], ['1400/01/01']],
        ] as [$today, $rule, $pass, $fail]) {
            $this->travelToJalali("$today 14:00");
            foreach ($pass as $value) {
                $this->assertNull(self::message($value, [$rule]), $value);
            }
            foreach ($fail as $value) {
                $this->assertNotNull(self::message($value, [$rule]), $value);
            }
        }
    }

    public function test_layouts_apply_to_both_sides(): void
    {
        $rule = JalaliRule::after('other')->layout('d/m/Y');
        $this->assertNull(self::message('02/01/1405', [$rule], ['other' => '01/01/1405']));
        $this->assertNotNull(self::message('01/01/1405', [$rule], ['other' => '01/01/1405']));
        $this->assertNotNull(self::message('1405/01/02', [$rule], ['other' => '01/01/1405']));
        $this->assertNull(self::message('02/01/1405', [JalaliRule::after('1405/01/01')->layout('d/m/Y')]));
    }

    public function test_fields(): void
    {
        $data = ['other' => '1405/10/05', 'day' => self::d(1405, 10, 5), 'at' => Carbon::parse('2026-12-26 08:00'), 'blank' => '', 'nested' => ['from' => '1405/10/05']];
        foreach ([JalaliRule::after('other'), JalaliRule::after('day'), JalaliRule::after('at'), JalaliRule::after('nested.from'), JalaliRule::between('day', '1405/10/06')] as $rule) {
            $this->assertNull(self::message('1405/10/06', [$rule], $data));
        }
        // A field that isn't a date can't be compared with.
        foreach (['blank', 'missing', 'nested'] as $field) {
            $this->assertNotNull(self::message('1405/10/06', [JalaliRule::after($field)], $data));
        }
        foreach ([5, 14051005, ['x'], true] as $value) {
            $this->assertNotNull(self::message($value, [JalaliRule::date()]));
        }
    }

    public function test_days_are_the_package_time_zones(): void
    {
        // 00:30 on 5 Dey in Tehran.
        $utc = JalaliDateTime::parse('1405-10-04 21:00', 'UTC');
        foreach ([$utc, $utc->toDateTime()] as $other) {
            $this->assertNull(self::message(self::d(1405, 10, 5), JalaliRule::equal($other)));
        }
        $this->assertNotNull(self::message($utc, JalaliRule::before('1405/10/05')));
    }

    public function test_words_for_the_clock(): void
    {
        foreach (['after:today' => '1405/10/06', 'before:tomorrow' => '1405/10/05', 'equal:yesterday' => '1405/10/04', 'after:now' => '1405/10/05 14:01'] as $rule => $value) {
            $this->assertNull(self::message($value, "jalali_$rule"));
            $this->assertNotNull(self::message('1405/10/05 13:00', "jalali_$rule") ?? self::message('1405/10/06', "jalali_$rule"));
        }
        $this->assertSame('The on field must be a date after 1405/10/05.', self::message('1405/10/05', 'jalali_after:today'));
    }

    public function test_text_from_outside_never_throws(): void
    {
        foreach (['9223372036854775807', '253402300800', '0001-01-01 00:00+14:00', "1405-10-05\0", "\xff", str_repeat('9', 100000)] as $value) {
            foreach (['jalali_date', 'jalali_datetime', 'jalali_format:U,Y-m-d', 'jalali_after:today', 'jalali_min_age:1'] as $rule) {
                $this->assertNotNull(self::message($value, $rule === 'jalali_format:U,Y-m-d' && $value === '253402300800' ? 'jalali_format:U' : $rule));
            }
        }
    }

    public function test_items_of_a_list(): void
    {
        $data = ['items' => [['from' => '1405/01/01', 'to' => '1405/01/02'], ['from' => '1405/01/05', 'to' => '1405/01/04']]];
        foreach ([[JalaliRule::after('items.*.from')], 'jalali_after:items.*.from'] as $rule) {
            $errors = Validator::make($data, ['items.*.from' => 'required', 'items.*.to' => $rule], [], ['items.*.from' => 'start', 'items.*.to' => 'end'])->errors();
            $this->assertSame(['items.1.to' => ['The end field must be a date after start.']], $errors->toArray());
        }
    }

    public function test_messages(): void
    {
        $data = ['other' => '1405/02/01'];
        foreach ([
            [JalaliRule::dateTime(), 'jalali_datetime', 'The on field must be a valid Jalali date and time.', 'on یک تاریخ و زمان شمسی معتبر نیست.'],
            [JalaliRule::after('1405/02/01'), 'jalali_after:1405/02/01', 'The on field must be a date after 1405/02/01.', 'on باید بعد از ۱۴۰۵/۰۲/۰۱ باشد.'],
            [JalaliRule::after('other'), 'jalali_after:other', 'The on field must be a date after other.', 'on باید بعد از other باشد.'],
            [JalaliRule::between('other', '1405/03/01'), 'jalali_between:other,1405/03/01', 'The on field must be a date from other to 1405/03/01.', 'on باید بین other و ۱۴۰۵/۰۳/۰۱ باشد.'],
            [JalaliRule::minAge(68), 'jalali_min_age:68', 'The on field must be the birthday of someone at least 68 years old.', 'با توجه به on، سن باید حداقل ۶۸ سال باشد.'],
            [JalaliRule::format('d/m/Y'), 'jalali_format:d/m/Y', 'The on field must be a Jalali date written as 25/10/1405.', 'on باید یک تاریخ شمسی مانند ۲۵/۱۰/۱۴۰۵ باشد.'],
        ] as [$rule, $text, $english, $persian]) {
            foreach ([[$rule], $text] as $rules) {
                $this->app->setLocale('en');
                $this->assertSame($english, self::message('1405/01/01', $rules, $data));
                $this->app->setLocale('fa');
                $this->assertSame($persian, self::message('1405/01/01', $rules, $data));
            }
        }

        // The application's own messages.
        $this->assertSame('Not before ۱۴۰۵/۰۲/۰۱', self::message('1405/01/01', [JalaliRule::after('1405/02/01')->message('Not before :date')]));
        $this->assertSame('on: after ۱۴۰۵/۰۲/۰۱', self::message('1405/01/01', 'jalali_after:1405/02/01', [], ['on.jalali_after' => ':attribute: after :date']));
        // Digits are Latin in a message that has no translation.
        $this->app->setLocale('de');
        $this->assertSame('The on field must be a date after 1405/02/01.', self::message('1405/01/01', 'jalali_after:1405/02/01'));
        $this->app->setLocale('en');
        $this->app['translator']->addLines(['validation.jalali_date' => 'Bad :attribute'], 'en');
        $this->assertSame('Bad on', self::message('x', 'jalali_date'));
    }

    public function test_every_message_has_a_translation(): void
    {
        $keys = [];
        foreach (JalaliRule::NAMES as $name => $method) {
            $rule = JalaliRule::named($name, match ($method) {
                'between' => ['1405/01/01', '1405/01/01'], 'format' => ['Y'], 'minAge', 'maxAge' => ['1'], default => ['1405/01/01'],
            }, Validator::make([], []));
            $keys[] = (fn (): string => $this->message)->call($rule);
        }
        foreach (['fa', 'ar'] as $locale) {
            $file = json_decode(file_get_contents(__DIR__."/../../lang/$locale.json"), true);
            $this->assertEqualsCanonicalizing($keys, array_keys($file));
        }
    }

    public function test_a_mistake_in_a_rule_is_an_error(): void
    {
        foreach ([fn () => JalaliRule::after('1404-12-30'), fn () => self::message('1405/01/01', 'jalali_after'), fn () => self::message('1405/01/01', 'jalali_between:x'), fn () => self::message('1405/01/01', 'jalali_min_age:abc')] as $make) {
            try {
                $make();
                $this->fail();
            } catch (InvalidArgumentException) {
                $this->addToAssertionCount(1);
            }
        }
    }
}
