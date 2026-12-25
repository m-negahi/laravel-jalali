package jalali

import "strings"

// ToPersianDigits replaces the Latin and Arabic digits in text with Persian
// ones, so "1405/10/05" becomes "۱۴۰۵/۱۰/۰۵".
func ToPersianDigits(text string) string {
	return replaceDigits(text, '۰')
}

// ToArabicDigits replaces the Latin and Persian digits in text with Arabic
// ones, such as "٤" and "٥".
func ToArabicDigits(text string) string {
	return replaceDigits(text, '٠')
}

// ToLatinDigits replaces the Persian and Arabic digits in text with Latin
// ones. Everything in this package that reads a date does so by itself.
func ToLatinDigits(text string) string {
	return replaceDigits(text, '0')
}

func replaceDigits(text string, zero rune) string {
	return strings.Map(func(r rune) rune {
		for _, from := range [...]rune{'0', '۰', '٠'} {
			if r >= from && r <= from+9 {
				return zero + r - from
			}
		}

		return r
	}, text)
}
