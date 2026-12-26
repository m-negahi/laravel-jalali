<?php

namespace Negahi\Jalali\Tests\Models;

use Negahi\Jalali\JalaliDate;
use Negahi\Jalali\JalaliDateTime;

/** Keeps the timestamps that Eloquent fills in as Jalali too. */
class StampedBooking extends Booking
{
    protected $casts = [
        'starts_on' => JalaliDate::class, 'created_at' => JalaliDateTime::class, 'updated_at' => JalaliDateTime::class,
    ];
}
