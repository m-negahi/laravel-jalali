<?php

// Writes php/resources from holidays.json and locales.json, because PHP keeps arrays in
// the memory that its processes share, and would read JSON again for each request:
//
//     php php/tools/build-resources.php

require __DIR__.'/../vendor/autoload.php';

use Negahi\Jalali\Locales;

$root = dirname(__DIR__, 2);
$read = static fn (string $file): array => json_decode(file_get_contents("$root/$file"), true, flags: JSON_THROW_ON_ERROR);

$export = static function (mixed $value, int $depth = 0) use (&$export): string {
    if (! is_array($value)) {
        return var_export($value, true);
    }
    $list = array_is_list($value);
    $items = [];
    foreach ($value as $key => $item) {
        $items[] = ($list ? '' : var_export($key, true).' => ').$export($item, $depth + 1);
    }
    if ($list && ! is_array($value[0] ?? null)) {
        return '['.implode(', ', $items).']';
    }
    $indent = str_repeat('    ', $depth + 1);

    return "[\n$indent".implode(",\n$indent", $items).",\n".substr($indent, 4).']';
};
$write = static function (string $file, string $source, array $value) use ($root, $export): void {
    file_put_contents("$root/php/resources/$file", "<?php\n\n// Made from $source by php/tools/build-resources.php.\n\nreturn ".$export($value).";\n");
};

$locales = [];
foreach ($read('locales.json') as $locale => $messages) {
    $messages['plural_units'] ??= $messages['units'];
    $messages['short_months'] = array_map(Locales::firstLetters(...), $messages['months']);
    $locales[$locale] = $messages;
}
$write('locales.php', 'locales.json', $locales);

$number = static fn (string $day): int => (int) str_replace('-', '', $day);
$holidays = ['every_year' => [], 'by_date' => [], 'years' => []];
$file = $read('holidays.json');
foreach ($file['every_year'] as $occasion) {
    $holidays['every_year'][$number($occasion['day'])] = [$occasion['fa'], $occasion['en']];
}
foreach ($file['by_year'] as $occasion) {
    foreach ($occasion['days'] as $day) {
        $holidays['by_date'][$number($day)][] = [$occasion['fa'], $occasion['en']];
        $holidays['years'][(int) $day] = true;
    }
}
ksort($holidays['by_date']);
ksort($holidays['years']);
$write('holidays.php', 'holidays.json', $holidays);
