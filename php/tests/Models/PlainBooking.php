<?php

namespace Negahi\Jalali\Tests\Models;

use Illuminate\Database\Eloquent\Model;
use Negahi\Jalali\SerializesJalaliDates;

/** Reads the same rows with Laravel's own types. */
class PlainBooking extends Model
{
    use SerializesJalaliDates;

    protected $table = 'bookings';

    protected $guarded = [];

    /** @var array<string, string> */
    protected $casts = ['starts_on' => 'date', 'ends_on' => 'date:Y-m-d', 'paid_at' => 'datetime'];
}
