package jalali

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"time"

	"go.laravel.com/date"
)

// JSON wraps a value so that every time.Time and date.Date inside it encodes as
// a Jalali date, at any depth. It lets a model keep the time.Time fields that
// Laravel fills in, such as CreatedAt, and still answer with Jalali dates:
//
//	return web.JSON(jalali.JSON(orders))
//
// A nil pointer stays null, and a zero time.Time or date.Date is null too.
func JSON(value any) json.MarshalerTo {
	return jsonValue{value}
}

type jsonValue struct {
	value any
}

var jsonMarshalers = json.JoinMarshalers(
	json.MarshalToFunc(func(enc *jsontext.Encoder, t time.Time) error {
		if t.IsZero() {
			return enc.WriteToken(jsontext.Null)
		}
		return enc.WriteToken(jsontext.String(From(t).String()))
	}),
	json.MarshalToFunc(func(enc *jsontext.Encoder, d date.Date) error {
		if d.IsZero() {
			return enc.WriteToken(jsontext.Null)
		}
		return enc.WriteToken(jsontext.String(FromDate(d).String()))
	}),
)

func (v jsonValue) MarshalJSONTo(enc *jsontext.Encoder) error {
	return json.MarshalEncode(enc, v.value, json.WithMarshalers(
		json.JoinMarshalers(jsonMarshalers, enclosing(enc)),
	))
}

// enclosing returns the marshalers that already apply, which
// [json.WithMarshalers] would otherwise replace.
func enclosing(enc *jsontext.Encoder) *json.Marshalers {
	marshalers, _ := json.GetOption(enc.Options(), json.WithMarshalers)

	return marshalers
}

// MarshalJSON lets encoders of the standard library's first JSON package use
// the wrapper too.
func (v jsonValue) MarshalJSON() ([]byte, error) {
	return json.Marshal(v)
}
