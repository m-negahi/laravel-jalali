package jalali

import "strings"

type numerals struct {
	zero, minus string
	and         string
	// ones are 1 to 19, tens are 20 to 90, and hundreds are 100 to 900.
	ones     [19]string
	tens     [8]string
	hundreds [9]string
	scales   [6]string
	tensJoin string
}

var persianNumerals = numerals{
	zero: "صفر", minus: "منفی", and: " و ", tensJoin: " و ",
	ones: [19]string{
		"یک", "دو", "سه", "چهار", "پنج", "شش", "هفت", "هشت", "نه", "ده",
		"یازده", "دوازده", "سیزده", "چهارده", "پانزده", "شانزده", "هفده", "هجده", "نوزده",
	},
	tens:     [8]string{"بیست", "سی", "چهل", "پنجاه", "شصت", "هفتاد", "هشتاد", "نود"},
	hundreds: [9]string{"صد", "دویست", "سیصد", "چهارصد", "پانصد", "ششصد", "هفتصد", "هشتصد", "نهصد"},
	scales:   [6]string{"هزار", "میلیون", "میلیارد", "تریلیون", "کوادریلیون", "کوینتیلیون"},
}

var englishNumerals = numerals{
	zero: "zero", minus: "minus", and: " ", tensJoin: "-",
	ones: [19]string{
		"one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
		"eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
	},
	tens: [8]string{"twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"},
	hundreds: [9]string{
		"one hundred", "two hundred", "three hundred", "four hundred", "five hundred",
		"six hundred", "seven hundred", "eight hundred", "nine hundred",
	},
	scales: [6]string{"thousand", "million", "billion", "trillion", "quadrillion", "quintillion"},
}

// NumberToWords writes a number in words, such as "یک هزار و چهارصد و پنج" for
// 1405. English writes English words, and every other language Persian ones.
func NumberToWords(n int64, locale Locale) string {
	words := &persianNumerals
	if locale == English {
		words = &englishNumerals
	}
	if n == 0 {
		return words.zero
	}

	rest := uint64(n)
	if n < 0 {
		rest = -rest
	}
	var groups []string
	for scale := -1; rest > 0; scale++ {
		if group := int(rest % 1000); group > 0 {
			text := words.group(group)
			if scale >= 0 {
				text += " " + words.scales[scale]
			}
			groups = append([]string{text}, groups...)
		}
		rest /= 1000
	}
	text := strings.Join(groups, words.and)
	if n < 0 {
		return words.minus + " " + text
	}

	return text
}

func (w *numerals) group(n int) string {
	var parts []string
	if n >= 100 {
		parts = append(parts, w.hundreds[n/100-1])
		n %= 100
	}
	switch {
	case n == 0:
	case n < 20:
		parts = append(parts, w.ones[n-1])
	case n%10 == 0:
		parts = append(parts, w.tens[n/10-2])
	default:
		parts = append(parts, w.tens[n/10-2]+w.tensJoin+w.ones[n%10-1])
	}

	return strings.Join(parts, w.and)
}

// ordinalWords turns a number in words into its ordinal, such as "سوم" or
// "twenty-first".
func ordinalWords(words string, locale Locale) string {
	if locale == English {
		for _, irregular := range [][2]string{
			{"one", "first"}, {"two", "second"}, {"three", "third"}, {"five", "fifth"},
			{"eight", "eighth"}, {"nine", "ninth"}, {"twelve", "twelfth"}, {"y", "ieth"},
		} {
			if stem, ok := strings.CutSuffix(words, irregular[0]); ok {
				return stem + irregular[1]
			}
		}

		return words + "th"
	}
	if stem, ok := strings.CutSuffix(words, "سه"); ok {
		return stem + "سوم"
	}
	if strings.HasSuffix(words, "سی") {
		return words + "\u200cام"
	}

	return words + "م"
}
