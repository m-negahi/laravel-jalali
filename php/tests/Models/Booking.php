<?php

namespace Negahi\Jalali\Tests\Models;

use Illuminate\Database\Eloquent\Casts\Attribute;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Negahi\Jalali\JalaliDate;
use Negahi\Jalali\JalaliDateTime;

class Booking extends Model
{
    protected $table = 'bookings';

    protected $guarded = [];

    protected $casts = [
        'starts_on' => JalaliDate::class,
        'ends_on' => JalaliDate::class,
        'paid_at' => JalaliDateTime::class,
        'sent_at' => JalaliDateTime::class,
    ];

    protected function startsIn(): Attribute
    {
        return Attribute::get(fn (): string => $this->starts_on->format('j F'));
    }

    public function children(): HasMany
    {
        return $this->hasMany(self::class, 'parent_id');
    }
}
