<?php

namespace Negahi\Jalali;

use Closure;
use DateTimeInterface;
use Illuminate\Contracts\Validation\ValidationRule;
use Illuminate\Contracts\Validation\ValidatorAwareRule;
use Illuminate\Support\Arr;
use Illuminate\Validation\Validator;
use InvalidArgumentException;

/**
 * The validation rules for Jalali dates, beside Laravel's own:
 *
 *     'starts_on' => ['required', JalaliRule::date(), JalaliRule::todayOrAfter()],
 *     'ends_on' => ['required', JalaliRule::date(), JalaliRule::afterOrEqual('starts_on')],
 *
 * Each also has a name for rules written as text, such as
 * 'required|jalali_date|jalali_after_or_equal:starts_on'. A rule that compares accepts
 * a date with a time too, so add date() for a day alone. A field may have any text that
 * JalaliDateTime::parse() reads, or that is in a format of the settings. For another layout, use format(), and give the
 * layout to the other rules on the field with layout(). Laravel's own date, after,
 * and before rules read a Gregorian date, so use these in their place.
 */
final class JalaliRule implements ValidationRule, ValidatorAwareRule
{
    /** The rules written as text, and the method of each. */
    public const NAMES = [
        'jalali_date' => 'date',
        'jalali_datetime' => 'dateTime',
        'jalali_format' => 'format',
        'jalali_after' => 'after',
        'jalali_after_or_equal' => 'afterOrEqual',
        'jalali_before' => 'before',
        'jalali_before_or_equal' => 'beforeOrEqual',
        'jalali_equal' => 'equal',
        'jalali_not_equal' => 'notEqual',
        'jalali_between' => 'between',
        'jalali_after_today' => 'afterToday',
        'jalali_today_or_after' => 'todayOrAfter',
        'jalali_before_today' => 'beforeToday',
        'jalali_today_or_before' => 'todayOrBefore',
        'jalali_future' => 'future',
        'jalali_past' => 'past',
        'jalali_working_day' => 'workingDay',
        'jalali_min_age' => 'minAge',
        'jalali_max_age' => 'maxAge',
    ];

    /** @var list<string> */
    private array $layouts = [];

    /** @var array<string, string> */
    private array $replace = [];

    private ?Validator $validator = null;

    /**
     * @param  Closure(JalaliDate|JalaliDateTime, list<JalaliDate|JalaliDateTime>): bool  $passes
     * @param  list<JalaliDate|JalaliDateTime|string>  $others  Text is the name of a field.
     */
    private function __construct(
        private string $message,
        private readonly Closure $passes,
        private readonly array $others = [],
    ) {}

    /** A real Jalali date without a time, such as "1405/10/05", "1405-10-05", or "۵ دی ۱۴۰۵". */
    public static function date(): self
    {
        return new self('The :attribute field must be a valid Jalali date.',
            static fn ($value): bool => $value instanceof JalaliDate);
    }

    /** A real Jalali date with a time, such as "1405/10/05 14:30". */
    public static function dateTime(): self
    {
        return new self('The :attribute field must be a valid Jalali date and time.',
            static fn ($value): bool => $value instanceof JalaliDateTime);
    }

    /** Text in one of the layouts, with the letters of format(), such as format('d/m/Y'). */
    public static function format(string $layout, string ...$layouts): self
    {
        $layouts = [$layout, ...array_values($layouts)];
        $sample = JalaliDateTime::of(1405, 10, 25, 14, 30);
        $rule = new self('The :attribute field must be a Jalali date written as :example.', static fn (): bool => true);
        $rule->layouts = $layouts;
        $rule->replace = [
            'example' => implode(', ', array_map(static fn (string $layout): string => $sample->format($layout), $layouts)),
            'format' => implode(', ', $layouts),
        ];

        return $rule;
    }

    /**
     * A date after another, which is the name of a field ('starts_on', 'items.*.starts_on'),
     * a date, Jalali text ('1405/01/01'), or one of 'now', 'today', 'tomorrow', and 'yesterday'.
     *
     * A date compares with a moment by its day, so a date isn't after a moment on the
     * same day.
     *
     * @throws InvalidArgumentException when text that starts with a digit isn't a real date.
     */
    public static function after(DateTimeInterface|JalaliDateTime|JalaliDate|string $other): self
    {
        return self::compared('The :attribute field must be a date after :date.', $other, static fn (int $order): bool => $order > 0);
    }

    /** The other date or a later one. It is as in after(). */
    public static function afterOrEqual(DateTimeInterface|JalaliDateTime|JalaliDate|string $other): self
    {
        return self::compared('The :attribute field must be :date or a later date.', $other, static fn (int $order): bool => $order >= 0);
    }

    /** A date before another, which is as in after(). */
    public static function before(DateTimeInterface|JalaliDateTime|JalaliDate|string $other): self
    {
        return self::compared('The :attribute field must be a date before :date.', $other, static fn (int $order): bool => $order < 0);
    }

    /** The other date or an earlier one. It is as in after(). */
    public static function beforeOrEqual(DateTimeInterface|JalaliDateTime|JalaliDate|string $other): self
    {
        return self::compared('The :attribute field must be :date or an earlier date.', $other, static fn (int $order): bool => $order <= 0);
    }

    /** The same date or moment as another, which is as in after(). */
    public static function equal(DateTimeInterface|JalaliDateTime|JalaliDate|string $other): self
    {
        return self::compared('The :attribute field must be the same date as :date.', $other, static fn (int $order): bool => $order === 0);
    }

    /** Another date or moment than the other, which is as in after(). */
    public static function notEqual(DateTimeInterface|JalaliDateTime|JalaliDate|string $other): self
    {
        return self::compared('The :attribute field must be a different date from :date.', $other, static fn (int $order): bool => $order !== 0);
    }

    /** A date from the first to the last, both included. Each is as in after(). */
    public static function between(DateTimeInterface|JalaliDateTime|JalaliDate|string $first, DateTimeInterface|JalaliDateTime|JalaliDate|string $last): self
    {
        return new self('The :attribute field must be a date from :min to :max.',
            static fn ($value, array $others): bool => self::order($value, $others[0]) >= 0 && self::order($value, $others[1]) <= 0,
            [self::other($first), self::other($last)]);
    }

    public static function afterToday(): self
    {
        return self::comparedWithToday('The :attribute field must be a date after today.', static fn (int $order): bool => $order > 0);
    }

    public static function todayOrAfter(): self
    {
        return self::comparedWithToday('The :attribute field must be today or a later date.', static fn (int $order): bool => $order >= 0);
    }

    public static function beforeToday(): self
    {
        return self::comparedWithToday('The :attribute field must be a date before today.', static fn (int $order): bool => $order < 0);
    }

    public static function todayOrBefore(): self
    {
        return self::comparedWithToday('The :attribute field must be today or an earlier date.', static fn (int $order): bool => $order <= 0);
    }

    /** A moment after now, or a date after today. */
    public static function future(): self
    {
        return new self('The :attribute field must be in the future.',
            static fn ($value): bool => self::order($value, JalaliDateTime::now()) > 0);
    }

    /** A moment before now, or a date before today. */
    public static function past(): self
    {
        return new self('The :attribute field must be in the past.',
            static fn ($value): bool => self::order($value, JalaliDateTime::now()) < 0);
    }

    /** A date that is neither in the weekend nor a holiday. */
    public static function workingDay(): self
    {
        return new self('The :attribute field must be a working day.', static fn ($value): bool => self::day($value)->isWorkingDay());
    }

    /** The birthday of someone who is at least that old today, and was born by today. */
    public static function minAge(int $years): self
    {
        $rule = new self('The :attribute field must be the birthday of someone at least :min years old.',
            static fn ($value): bool => ! self::day($value)->isFuture() && self::day($value)->age() >= $years);
        $rule->replace = ['min' => (string) $years];

        return $rule;
    }

    /** The birthday of someone who is at most that old today, and was born by today. */
    public static function maxAge(int $years): self
    {
        $rule = new self('The :attribute field must be the birthday of someone at most :max years old.',
            static fn ($value): bool => ! self::day($value)->isFuture() && self::day($value)->age() <= $years);
        $rule->replace = ['max' => (string) $years];

        return $rule;
    }

    /** @param Closure(int): bool $passes */
    private static function compared(string $message, DateTimeInterface|JalaliDateTime|JalaliDate|string $other, Closure $passes): self
    {
        return new self($message, static fn ($value, array $others): bool => $passes(self::order($value, $others[0])), [self::other($other)]);
    }

    /** @param Closure(int): bool $passes */
    private static function comparedWithToday(string $message, Closure $passes): self
    {
        return new self($message, static fn ($value): bool => $passes(self::day($value)->compare(JalaliDate::today())));
    }

    private static function other(DateTimeInterface|JalaliDateTime|JalaliDate|string $other): JalaliDate|JalaliDateTime|string
    {
        if ($other instanceof DateTimeInterface) {
            return JalaliDateTime::from($other);
        }
        if (! is_string($other) || preg_match('/^\d/', Words::toLatinDigits($other)) !== 1) {
            return $other;
        }

        return Parser::read($other) ?? throw new InvalidArgumentException("A validation rule has \"$other\", which isn't a Jalali date.");
    }

    /** The day in the package's time zone. */
    private static function day(JalaliDate|JalaliDateTime $value): JalaliDate
    {
        return $value instanceof JalaliDate ? $value : JalaliDateTime::from($value)->date;
    }

    private static function order(JalaliDate|JalaliDateTime $value, JalaliDate|JalaliDateTime $other): int
    {
        return $value instanceof JalaliDateTime && $other instanceof JalaliDateTime
            ? $value->compare($other)
            : self::day($value)->compare(self::day($other));
    }

    /** The rule with another message, which may use the same placeholders, such as :attribute and :date. */
    public function message(string $message): self
    {
        $rule = clone $this;
        $rule->message = $message;

        return $rule;
    }

    /** The rule reading text in one of the layouts, in the field and in a field it compares with. */
    public function layout(string $layout, string ...$layouts): self
    {
        $rule = clone $this;
        $rule->layouts = [$layout, ...array_values($layouts)];

        return $rule;
    }

    /** @param Validator $validator */
    public function setValidator($validator): self
    {
        $this->validator = $validator;

        return $this;
    }

    public function validate(string $attribute, mixed $value, Closure $fail): void
    {
        if (! $this->passes($attribute, $value)) {
            $fail($this->message)->translate($this->replacements($attribute));
        }
    }

    /**
     * Makes the rule that has a name in rules written as text.
     *
     * @internal
     *
     * @param  list<string>  $parameters
     */
    public static function named(string $name, array $parameters, Validator $validator): self
    {
        $method = self::NAMES[$name];
        $needed = match ($method) {
            'after', 'afterOrEqual', 'before', 'beforeOrEqual', 'equal', 'notEqual', 'format', 'minAge', 'maxAge' => 1,
            'between' => 2,
            default => 0,
        };
        if (count($parameters) < $needed) {
            throw new InvalidArgumentException("Validation rule $name requires at least $needed parameters.");
        }

        if (($method === 'minAge' || $method === 'maxAge') && ! ctype_digit($parameters[0])) {
            throw new InvalidArgumentException("Validation rule $name needs a number of years, not \"{$parameters[0]}\".");
        }

        $rule = match ($method) {
            'format' => self::format(...$parameters),
            'minAge', 'maxAge' => self::$method((int) $parameters[0]),
            default => self::$method(...array_slice($parameters, 0, $needed)),
        };

        return $rule->setValidator($validator);
    }

    /** @internal */
    public function passes(string $attribute, mixed $value): bool
    {
        $value = $this->read($value);
        if ($value === null) {
            return false;
        }

        $others = [];
        foreach ($this->others as $other) {
            if (is_string($other)) {
                $other = self::relative($other) ?? $this->read($this->fieldValue(self::sibling($attribute, $other)));
                if ($other === null) {
                    return false;
                }
            }
            $others[] = $other;
        }

        return ($this->passes)($value, $others);
    }

    /**
     * The message of a rule written as text, which Laravel doesn't translate itself.
     *
     * @internal
     */
    public function translated(string $attribute): string
    {
        $translator = $this->validator?->getTranslator();
        $replace = $this->replacements($attribute) + ['attribute' => $this->label($attribute)];

        return $translator === null ? $this->message : (string) $translator->get($this->message, $replace);
    }

    /**
     * What the message has in place of its placeholders.
     *
     * @internal
     *
     * @return array<string, string>
     */
    public function replacements(string $attribute): array
    {
        $digits = $this->hasPersianDigits() ? Words::toPersianDigits(...) : strval(...);

        $replace = $this->replace;
        foreach (['example', 'min', 'max'] as $key) {
            if (isset($replace[$key])) {
                $replace[$key] = $digits($replace[$key]);
            }
        }
        foreach ($this->others as $i => $other) {
            $other = is_string($other) ? self::relative($other) ?? $other : $other;
            $label = match (true) {
                is_string($other) => $this->label(self::sibling($attribute, $other)),
                $other instanceof JalaliDate => $digits($other->format('Y/m/d')),
                default => $digits($other->format('Y/m/d H:i')),
            };
            if (count($this->others) === 2) {
                $replace[$i === 0 ? 'min' : 'max'] = $label;
            } else {
                $replace['date'] = $replace['other'] = $label;
            }
        }

        return $replace;
    }

    /** Whether the message is in a language that the package writes with its own digits. */
    private function hasPersianDigits(): bool
    {
        $translator = $this->validator?->getTranslator();
        $locale = $translator === null ? 'en' : strtr($translator->getLocale(), '-', '_');
        $language = strstr($locale, '_', true) ?: $locale;

        return $language === 'fa' || $language !== 'en' && $translator !== null
            && (Locales::has($locale) || Locales::has($language)) && $translator->get($this->message) !== $this->message;
    }

    /** A day that the rule reads from the clock when it runs. */
    private static function relative(string $name): JalaliDate|JalaliDateTime|null
    {
        return match ($name) {
            'now' => JalaliDateTime::now(),
            'today' => JalaliDate::today(),
            'tomorrow' => JalaliDate::tomorrow(),
            'yesterday' => JalaliDate::yesterday(),
            default => null,
        };
    }

    private function label(string $field): string
    {
        return $this->validator?->getDisplayableAttribute($field) ?? $field;
    }

    private function fieldValue(string $field): mixed
    {
        return $this->validator === null ? null : Arr::get($this->validator->getData(), $field);
    }

    /** The field with the same indexes as the attribute, so 'items.*.from' beside "items.3.to" is "items.3.from". */
    private static function sibling(string $attribute, string $field): string
    {
        if (! str_contains($field, '*')) {
            return $field;
        }

        $segments = explode('.', $attribute);
        $names = explode('.', $field);
        foreach ($names as $i => $name) {
            $names[$i] = $name === '*' ? $segments[$i] ?? $name : $name;
        }

        return implode('.', $names);
    }

    /** Reads a date from a field's value. */
    private function read(mixed $value): JalaliDate|JalaliDateTime|null
    {
        if ($value instanceof JalaliDate || $value instanceof JalaliDateTime) {
            return $value;
        }
        if ($value instanceof DateTimeInterface) {
            return JalaliDateTime::from($value);
        }
        if (! is_string($value)) {
            return null;
        }
        if ($this->layouts === []) {
            return Parser::field($value);
        }

        foreach ($this->layouts as $layout) {
            if (($time = Parser::format($layout, $value)) !== null) {
                return Formatter::hasClock($layout) ? $time : $time->date;
            }
        }

        return null;
    }
}
