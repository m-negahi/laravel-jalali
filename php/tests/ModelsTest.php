<?php

namespace Negahi\Jalali\Tests;

use Carbon\Carbon;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Blade;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;
use Illuminate\Support\Facades\Validator;
use Illuminate\Validation\Rule;
use InvalidArgumentException;
use Negahi\Jalali\InvalidDateException;
use Negahi\Jalali\Jalali;
use Negahi\Jalali\Period;
use Negahi\Jalali\Tests\Models\Booking;
use Negahi\Jalali\Tests\Models\PlainBooking;
use Negahi\Jalali\Tests\Models\StampedBooking;
use PHPUnit\Framework\Attributes\TestWith;

final class ModelsTest extends TestCase
{
    protected function defineEnvironment($app): void
    {
        $url = getenv('JALALI_TEST_DATABASE_URL') ?: null;
        $app['config']->set('database.default', 'jalali');
        $app['config']->set('database.connections.jalali', $url === null
            ? ['driver' => 'sqlite', 'database' => ':memory:', 'prefix' => '']
            : ['url' => $url, 'driver' => strstr($url, ':', true), 'prefix' => '', 'charset' => str_starts_with($url, 'pgsql') ? 'utf8' : 'utf8mb4']);
    }

    protected function setUp(): void
    {
        parent::setUp();

        Schema::dropIfExists('bookings');
        Schema::create('bookings', function (Blueprint $table) {
            $table->id();
            $table->unsignedBigInteger('parent_id')->nullable();
            $table->date('starts_on');
            $table->date('ends_on')->nullable();
            $table->dateTime('paid_at')->nullable();
            $table->dateTime('sent_at')->nullable();
            $table->timestamps();
        });
    }

    #[TestWith(['UTC', '2026-12-25 21:00:00'])]
    #[TestWith(['Asia/Tehran', '2026-12-26 00:30:00'])]
    public function test_models_keep_gregorian_columns(string $timezone, string $column): void
    {
        config(['app.timezone' => $timezone]);
        date_default_timezone_set($timezone);

        $booking = Booking::create([
            'starts_on' => self::d(1405, 10, 5), 'ends_on' => '۱۴۰۵/۱۲/۲۹', 'paid_at' => '1405/10/05 00:30', 'sent_at' => self::at('1405-10-05 01:15:30'),
        ]);
        Booking::create(['starts_on' => '1405-11-01', 'paid_at' => '1405-11-01']);

        $raw = DB::table('bookings')->first();
        $this->assertSame('2026-12-26', $raw->starts_on);
        $this->assertSame($column, $raw->paid_at);
        $plain = PlainBooking::first();
        $this->assertTrue($plain->paid_at->eq(Carbon::parse('2026-12-25 21:00:00', 'UTC')));

        $read = Booking::first();
        $this->assertEquals($booking->starts_on, $read->starts_on);
        $this->assertEquals(self::d(1405, 12, 29), $read->ends_on);
        $this->assertSame('1405-10-05 00:30:00', $read->paid_at->toJalali());
        $this->assertSame('1405-10-05 01:15:30', $read->sent_at->toJalali());
        $this->assertSame('شنبه 5 دی 1405', $read->starts_on->format('l j F Y'));
        $this->assertSame('5 دی', $read->starts_in);
        $this->assertSame(1405, $read->paid_at->year);
        $this->assertNull(Booking::find(2)->ends_on);
        $this->assertNull(Booking::find(2)->sent_at);

        // Changing a date saves it, and reading one doesn't.
        $this->assertFalse($read->isDirty());
        $read->starts_on = $read->starts_on->addDays(0);
        $read->paid_at = Carbon::parse('2026-12-25 21:00:00', 'UTC');
        $this->assertFalse($read->isDirty());
        $read->starts_on = $read->starts_on->addMonths(1);
        $read->ends_on = null;
        $this->assertSame(['starts_on', 'ends_on'], array_keys($read->getDirty()));
        $read->save();
        $this->assertDatabaseHas('bookings', ['id' => 1, 'starts_on' => '2027-01-25', 'ends_on' => null]);

        $dey = Period::month(1405, 10);
        $bahman = Period::month(1405, 11);
        $this->assertSame(1, Booking::query()->tap($dey->within('paid_at'))->count());
        $this->assertSame(1, Booking::query()->tap($bahman->within('bookings.paid_at'))->count());
        $this->assertSame(0, Booking::query()->tap($dey->within('starts_on'))->count());
        $this->assertSame(2, Booking::query()->tap($bahman->within('starts_on'))->count());
        $this->assertSame(2, DB::table('bookings')->tap($bahman->within('starts_on', date: true))->count());
        $this->assertSame(1, DB::table('bookings')->tap($bahman->within('paid_at'))->count());

        $this->assertSame(1, Booking::where('starts_on', '>', self::d(1405, 11, 1))->count());
        $this->assertSame(1, Booking::where('paid_at', self::at('1405-10-05 00:30'))->count());
        $this->assertSame(0, Booking::where('paid_at', '<=', self::at('1405-10-05 00:29:59'))->count());
        $this->assertSame(2, Booking::whereBetween('starts_on', [self::d(1405, 11, 1), self::d(1405, 11, 5)])->count());
        $this->assertSame(1, Booking::whereIn('starts_on', [self::d(1405, 11, 5)])->count());
        $this->assertSame(1, Booking::whereDate('starts_on', self::d(1405, 11, 5))->count());
        $this->assertSame(1, DB::table('bookings')->where('id', 1)->update(['ends_on' => self::d(1405, 12, 1), 'sent_at' => self::at('1405-12-01 03:30')]));
        $this->assertSame('1405-12-01 1405-12-01 03:30:00', Booking::find(1)->ends_on->toJalali().' '.Booking::find(1)->sent_at->toJalali());
    }

    public function test_the_columns_that_other_code_writes(): void
    {
        $booking = (new Booking)->setRawAttributes([
            'starts_on' => '2026-12-26 00:00:00', 'ends_on' => '0000-00-00', 'paid_at' => '2026-12-25 21:00:00.123456+00', 'sent_at' => '0000-00-00 00:00:00',
        ], true);
        $this->assertEquals(self::d(1405, 10, 5), $booking->starts_on);
        $this->assertNull($booking->ends_on);
        $this->assertNull($booking->sent_at);
        $this->assertSame('1405-10-05 00:30:00.123456', $booking->paid_at->format('Y-m-d H:i:s.u'));
        $booking->starts_on = '1405/10/05';
        $this->assertFalse($booking->isDirty('starts_on') && method_exists($booking, 'compareClassCastableAttribute'));

        // Laravel's cast writes a date with a time to SQLite.
        PlainBooking::create(['starts_on' => '2026-12-26', 'paid_at' => now()]);
        $this->assertSame(1, Booking::query()->tap(Period::day(self::d(1405, 10, 5))->within('starts_on'))->count());
    }

    public function test_wrong_values_are_errors(): void
    {
        foreach (['1404-12-30', '2026-12-26', 'x'] as $text) {
            foreach (['starts_on', 'paid_at'] as $key) {
                try {
                    new Booking([$key => $text]);
                    $this->fail("$key accepts $text");
                } catch (InvalidDateException $e) {
                    $this->assertStringContainsString($text, $e->getMessage());
                }
            }
        }

        $this->expectException(InvalidArgumentException::class);
        new Booking(['starts_on' => ['x']]);
    }

    public function test_json(): void
    {
        $booking = Booking::create(['starts_on' => '1405-10-05', 'paid_at' => '1405-10-05 14:30']);
        $this->assertSame(
            ['starts_on' => '1405-10-05', 'ends_on' => null, 'paid_at' => '1405-10-05 14:30:00'],
            array_slice($booking->refresh()->toArray(), 2, 3),
        );
        $this->assertStringContainsString('"starts_on":"1405-10-05"', $booking->toJson());
        $this->assertSame('{"d":"1405-10-05","t":"1405-10-05 14:30:00"}', json_encode(['d' => $booking->starts_on, 't' => $booking->paid_at->inTimezone('UTC')]));

        $this->assertSame(
            ['1405-10-05', '1405-10-05 14:30:00'],
            [($plain = PlainBooking::first()->toArray())['starts_on'], $plain['paid_at']],
        );
        $this->assertSame(jalali(PlainBooking::first()->created_at)->toJalali(), $plain['created_at']);
        $this->assertInstanceOf(Carbon::class, PlainBooking::first()->created_at);
    }

    public function test_timestamps(): void
    {
        $this->travelToJalali('1405-10-05 14:30');
        $booking = StampedBooking::create(['starts_on' => '1405-10-05']);
        $this->assertSame('1405-10-05 14:30:00', $booking->fresh()->created_at->toJalali());

        $this->travelToJalali('1405-10-06 14:30');
        $booking->touch();
        $this->assertSame('1405-10-06 14:30:00', $booking->fresh()->updated_at->toJalali());
        $this->assertSame('1405-10-05 14:30:00', $booking->fresh()->created_at->toJalali());
        $this->assertSame('1405-10-06 14:30:00', $booking->fresh()->toArray()['updated_at']);

        $booking->update(['created_at' => self::at('1405-02-31 10:00')->toCarbon()]);
        $this->assertSame('1405-02-31 10:00:00', $booking->fresh()->created_at->toJalali());

        $booking->created_at = self::at('1405-02-31 11:00');
        $this->assertSame('1405-02-31 11:00:00', $booking->created_at->toJalali());

        // Eloquent reads 31 Ordibehesht as 31 February, and moves it.
        $this->expectExceptionMessage('toCarbon()');
        $booking->created_at = '1405-02-31';
    }

    public function test_count_by_month(): void
    {
        foreach ([
            '1402-12-29 23:59:59', '1403-01-01 00:00:00', '1403-01-31 23:59:59', '1403-02-01 00:00:00',
            '1403-07-30 23:59:59', '1403-12-30 23:59:59', '1404-01-01 00:00:00',
        ] as $text) {
            $day = self::at($text)->date;
            Booking::create(['starts_on' => $day, 'ends_on' => $day, 'paid_at' => $text, 'parent_id' => 1]);
        }

        $months = array_combine(range(1, 12), [2, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
        foreach (['paid_at', 'starts_on', 'ends_on', 'bookings.paid_at'] as $column) {
            $this->assertSame($months, Period::countByMonth(Booking::latest('id'), $column, 1403));
            $this->assertSame($months, Period::countByMonth(PlainBooking::query(), $column, 1403));
            $this->assertSame($months, Period::countByMonth(Booking::first()->children(), $column, 1403));
        }
        $this->assertSame($months, Period::countByMonth(DB::table('bookings'), 'starts_on', 1403, date: true));
        $this->assertSame(2, array_sum(Period::countByMonth($query = Booking::where('paid_at', '<', self::at('1403-02-01')), 'paid_at', 1403)));
        // The query itself stays as it was.
        $this->assertSame(3, $query->count());
        $this->assertSame(0, array_sum(Period::countByMonth(Booking::query(), 'paid_at', 1410)));

        foreach ([1402 => 1, 1403 => 5, 1404 => 1] as $year => $count) {
            foreach (['paid_at', 'starts_on'] as $column) {
                $this->assertSame($count, Booking::query()->tap(Period::year($year)->within($column))->count());
            }
        }
    }

    public function test_laravel_reads_the_dates_as_gregorian_where_it_makes_text_of_them(): void
    {
        $on = self::d(1405, 2, 31);
        $at = self::at('1405-02-31 14:30');

        // An attribute without a Jalali cast, and one that Eloquent fills in.
        $plain = PlainBooking::create(['starts_on' => $on, 'paid_at' => $at, 'created_at' => $at]);
        $row = DB::table('bookings')->first();
        $this->assertSame(['2026-05-21', '2026-05-21 11:00:00', '2026-05-21 11:00:00'], [substr($row->starts_on, 0, 10), $row->paid_at, $row->created_at]);
        $this->assertTrue($plain->paid_at->equalTo((string) $at));

        Booking::query()->delete();
        $booking = Booking::create(['starts_on' => $on, 'paid_at' => $at]);
        $this->assertSame(1, Booking::whereRaw('starts_on >= ?', [$on])->count());
        $this->assertSame(0, Booking::whereRaw('paid_at > ?', [$at])->count());

        $unique = fn (string $column, mixed $value) => Validator::make(['id' => $booking->id], ['id' => Rule::unique('bookings', 'id')->where($column, $value)]);
        $this->assertTrue($unique('starts_on', $on)->fails());
        $this->assertTrue($unique('paid_at', $at)->fails());
        $this->assertFalse($unique('paid_at', $at->addSeconds(1))->fails());
    }

    public function test_cursor_pagination_moves_on(): void
    {
        for ($day = 1; $day <= 5; $day++) {
            Booking::create(['starts_on' => self::d(1405, 2, $day), 'paid_at' => self::d(1405, 2, $day)]);
        }
        foreach (['starts_on', 'paid_at'] as $column) {
            $ids = [];
            $page = null;
            do {
                $page = Booking::orderBy($column)->cursorPaginate(2, cursor: $page?->nextCursor()?->encode());
                array_push($ids, ...$page->pluck('id'));
            } while ($page->hasMorePages() && count($ids) < 20);
            $this->assertSame(range(1, 5), $ids);
        }
    }

    public function test_the_year_limits_every_condition_of_a_count(): void
    {
        foreach (['1399-01-01', '1405-01-01', '1405-03-01', '1405-03-02', '1407-01-01'] as $i => $day) {
            Booking::create(['starts_on' => $day, 'parent_id' => $i % 2]);
        }
        $query = Booking::where('parent_id', 0)->orWhere('parent_id', 1);
        $this->assertSame([1 => 1, 3 => 2], array_filter(Period::countByMonth($query, 'starts_on', 1405)));
        $this->assertSame([1 => 1, 3 => 2], array_filter(Period::countByMonth(Booking::select('id')->distinct(), 'starts_on', 1405)));
        $this->assertSame(5, $query->count());
    }

    public function test_a_count_keeps_rows_apart_and_limits_a_union(): void
    {
        foreach (['1404-12-01', '1405-01-01', '1405-01-01', '1405-03-02', '1406-01-01'] as $i => $day) {
            Booking::create(['starts_on' => $day, 'paid_at' => $day, 'parent_id' => $i % 2]);
        }
        foreach (['starts_on', 'paid_at'] as $column) {
            $this->assertSame([1 => 2, 3 => 1], array_filter(Period::countByMonth(Booking::query()->distinct(), $column, 1405)));
            foreach ([
                Booking::where('parent_id', 0)->union(Booking::where('parent_id', 1)),
                Booking::where('parent_id', 0)->union(DB::table('bookings')->where('parent_id', 1)),
                Booking::where('parent_id', 0)->unionAll(Booking::where('id', '<', 0)->orWhere('parent_id', 1))->latest('id'),
            ] as $union) {
                $this->assertSame([1 => 2, 3 => 1], array_filter(Period::countByMonth($union, $column, 1405)));
                $this->assertCount(5, $union->get());
            }
        }
        foreach ([0, -1, 9378, PHP_INT_MAX] as $year) {
            $this->assertSame(array_fill(1, 12, 0), Period::countByMonth(Booking::query(), 'starts_on', $year));
        }
    }

    public function test_a_joined_tables_column_is_a_timestamp(): void
    {
        $sql = fn (string $column) => Booking::query()->tap(Period::month(1405, 1)->within($column))->toRawSql();
        $this->assertStringNotContainsString('2026-03-20', $sql('bookings.starts_on'));
        $this->assertStringContainsString('2026-03-20 20:30:00', $sql('shops.starts_on'));
    }

    public function test_attributes_read_the_format_of_the_settings(): void
    {
        Jalali::configure(['date_format' => 'Y-d-m', 'datetime_format' => 'd/m/Y H:i']);
        $booking = new Booking(['starts_on' => '1405-02-10', 'paid_at' => '05/10/1405 14:30']);
        $this->assertSame(['2026-12-23', '2026-12-26 11:00:00'], [$booking->getAttributes()['starts_on'], $booking->getAttributes()['paid_at']]);
        $this->assertSame(['starts_on' => '1405-02-10', 'paid_at' => '05/10/1405 14:30'], $booking->toArray());
        $this->assertTrue(Validator::make(['d' => '1405-02-10'], ['d' => 'jalali_date|jalali_equal:1405/10/02'])->passes());
    }

    public function test_a_fraction_of_a_second_in_the_column_is_not_a_change(): void
    {
        $booking = (new Booking)->setRawAttributes(['paid_at' => '2026-12-26 11:00:00.25'], true);
        $booking->paid_at = $booking->paid_at;
        $this->assertSame(! method_exists($booking, 'compareClassCastableAttribute'), $booking->isDirty());
    }

    public function test_views(): void
    {
        $this->travelToJalali('1405-10-05 17:30');
        $data = ['on' => self::d(1405, 10, 5), 'at' => Carbon::parse('2026-12-26 11:00', 'UTC'), 'none' => null];
        $this->assertSame(
            '5 دی 1405|1405/10/05 14:30|3 ساعت قبل|پنجم دی||۵ دی ۱۴۰۵|1405-10-05|امروز|5 Dey',
            Blade::render("{{ jdate(\$on) }}|{{ jdate(\$at, 'Y/m/d H:i') }}|{{ jago(\$at) }}|{{ jwords(\$on, 'jS F') }}|{{ jdate(\$none).jago(\$none).jwords(\$none) }}|{{ jdigits(jdate(\$on)) }}|{{ \$on }}|{{ jago(\$on) }}|{{ jdate(\$at, 'j F', 'en') }}", $data),
        );
    }
}
