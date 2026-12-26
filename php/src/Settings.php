<?php

namespace Negahi\Jalali;

use Closure;
use DateTimeZone;
use Exception;
use InvalidArgumentException;

/**
 * The package's settings, which every date in the process shares.
 *
 * @internal Change them in config/jalali.php or with Jalali::configure().
 */
final class Settings
{
    private static ?self $current = null;

    /** @var (Closure(): array<string, mixed>)|null */
    private static ?Closure $source = null;

    /** @var array<string, DateTimeZone> */
    private static array $timezones = [];

    /** @param array<int, true> $weekend */
    private function __construct(
        public readonly DateTimeZone $timezone,
        public readonly string $locale,
        public readonly string $dateFormat,
        public readonly string $dateTimeFormat,
        public readonly array $weekend,
        /** @var array<string, string|null> */
        public readonly array $holidays,
        public readonly ?string $holidaysFile,
    ) {}

    public static function get(): self
    {
        return self::$current ??= self::make(self::$source === null ? [] : (self::$source)());
    }

    /**
     * Reads the settings when a date first needs them, so a request without one
     * pays nothing.
     *
     * @param  (Closure(): array<string, mixed>)|null  $source
     */
    public static function use(?Closure $source): void
    {
        self::$source = $source;
        self::$current = null;
        if (class_exists(Holidays::class, false)) {
            Holidays::change(null);
        }
    }

    public static function timezone(DateTimeZone|string $timezone): DateTimeZone
    {
        if ($timezone instanceof DateTimeZone) {
            return $timezone;
        }

        try {
            return self::$timezones[$timezone] ??= new DateTimeZone($timezone);
        } catch (Exception) {
            throw new InvalidArgumentException("\"$timezone\" isn't a time zone such as Asia/Tehran.");
        }
    }

    /** @param array<string, mixed> $config */
    private static function make(array $config): self
    {
        $text = static fn (string $key, string $default): string => is_string($config[$key] ?? null) && $config[$key] !== ''
            ? $config[$key]
            : $default;

        // A server's clock is often in UTC, which isn't where its people are.
        $own = date_default_timezone_get();
        $name = $text('timezone', $own === 'UTC' ? 'Asia/Tehran' : $own);
        try {
            $timezone = self::timezone($name);
        } catch (InvalidArgumentException) {
            throw new InvalidArgumentException("JALALI_TIMEZONE is \"$name\", which isn't a time zone such as Asia/Tehran.");
        }

        $locale = strtr($text('locale', 'fa'), '-', '_');
        if (! Locales::has($locale)) {
            throw new InvalidArgumentException("JALALI_LOCALE is \"$locale\", which isn't a language that the package has: add it with Jalali::registerLocale(), or use one of fa, en, fa_AF, ar, az, haz, ku, and ps.");
        }

        $weekend = [];
        foreach ((array) ($config['weekend'] ?? ['thursday', 'friday']) as $day) {
            $weekend[self::weekday($day)->value] = true;
        }

        return new self(
            $timezone,
            $locale,
            $text('date_format', 'Y-m-d'),
            $text('datetime_format', 'Y-m-d H:i:s'),
            $weekend,
            (array) ($config['holidays'] ?? []),
            $text('holidays_file', '') ?: null,
        );
    }

    private static function weekday(mixed $day): Weekday
    {
        foreach (Weekday::cases() as $case) {
            if ($day === $case || $day === $case->value || is_string($day) && strcasecmp($day, $case->name) === 0) {
                return $case;
            }
        }

        throw new InvalidArgumentException('A day of the weekend must be a name such as "friday", not '.var_export($day, true).'.');
    }
}
