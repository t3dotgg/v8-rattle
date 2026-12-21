// From third_party/google_benchmark_chrome/src/src/string_util.cc, third_party/google_benchmark_chrome/src/src/string_util.h

use crate::builtin::__va_list_tag;
use crate::lib::array::array;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::utility::{make_pair_2, pair};
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::src::copies::lib::string::add_copy_string;
use crate::test_::common::copies::lib::math::pow;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, OneK};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn str_cat_imp<const N: usize>(out: Ptr<ostream>, f: Ptr<[i8; N]>) -> Ptr<ostream> {
    print_str(out, f.cast());
    out
}

#[inline]
pub unsafe fn str_cat_imp_ostream<const N: usize, const M: usize>(
    out: Ptr<ostream>,
    f: Ptr<[i8; N]>,
    rest: Ptr<i32>,
    rest_2: Ptr<[i8; M]>,
) -> Ptr<ostream> {
    print_str(out, f.cast());
    str_cat_imp_2(out, *rest, rest_2)
}

#[inline]
pub unsafe fn str_cat_imp_2<const N: usize>(out: Ptr<ostream>, f: i32, rest: Ptr<[i8; N]>) -> Ptr<ostream> {
    out.shl_i32(f);
    str_cat_imp(out, rest)
}

#[inline]
pub unsafe fn str_cat_imp_string<const N: usize>(
    out: Ptr<ostream>,
    f: Ptr<string>,
    rest: Ptr<[i8; N]>,
) -> Ptr<ostream> {
    print_string(out, f);
    str_cat_imp(out, rest)
}

#[inline]
pub unsafe fn str_cat_imp_i8(
    out: Ptr<ostream>,
    f: Ptr<string>,
    rest: Ptr<[i8; 6]>,
    rest_2: Ptr<i32>,
    rest_3: Ptr<[i8; 2]>,
) -> Ptr<ostream> {
    print_string(out, f);
    str_cat_imp_ostream(out, rest, rest_2, rest_3)
}

#[inline]
pub unsafe fn str_cat_i8(ret: Ptr<string>, args: Ptr<[i8; 28]>, args_2: Ptr<i32>, args_3: Ptr<[i8; 26]>) {
    rt::object!(ss = ostringstream::construct());
    str_cat_imp_ostream(ss.cast(), args, args_2, args_3);
    ss.str(ret);
}

#[inline]
pub unsafe fn str_cat<const N: usize>(ret: Ptr<string>, args: Ptr<string>, args_2: Ptr<[i8; N]>) {
    rt::object!(ss = ostringstream::construct());
    str_cat_imp_string(ss.cast(), args, args_2);
    ss.str(ret);
}

#[inline]
pub unsafe fn str_cat_i32(
    ret: Ptr<string>,
    args: Ptr<string>,
    args_2: Ptr<[i8; 6]>,
    args_3: Ptr<i32>,
    args_4: Ptr<[i8; 2]>,
) {
    rt::object!(ss = ostringstream::construct());
    str_cat_imp_i8(ss.cast(), args, args_2, args_3, args_4);
    ss.str(ret);
}

/// kilo, Mega, Giga, Tera, Peta, Exa, Zetta, Yotta.
pub static BIG_SI_UNITS: rt::Const<[Ptr<i8>; 8]> = rt::Const::new([
    Ptr::new(c"k".as_ptr()),
    Ptr::new(c"M".as_ptr()),
    Ptr::new(c"G".as_ptr()),
    Ptr::new(c"T".as_ptr()),
    Ptr::new(c"P".as_ptr()),
    Ptr::new(c"E".as_ptr()),
    Ptr::new(c"Z".as_ptr()),
    Ptr::new(c"Y".as_ptr()),
]);

/// Kibi, Mebi, Gibi, Tebi, Pebi, Exbi, Zebi, Yobi.
pub static BIG_IEC_UNITS: rt::Const<[Ptr<i8>; 8]> = rt::Const::new([
    Ptr::new(c"Ki".as_ptr()),
    Ptr::new(c"Mi".as_ptr()),
    Ptr::new(c"Gi".as_ptr()),
    Ptr::new(c"Ti".as_ptr()),
    Ptr::new(c"Pi".as_ptr()),
    Ptr::new(c"Ei".as_ptr()),
    Ptr::new(c"Zi".as_ptr()),
    Ptr::new(c"Yi".as_ptr()),
]);

/// milli, micro, nano, pico, femto, atto, zepto, yocto.
pub static SMALL_SI_UNITS: rt::Const<[Ptr<i8>; 8]> = rt::Const::new([
    Ptr::new(c"m".as_ptr()),
    Ptr::new(c"u".as_ptr()),
    Ptr::new(c"n".as_ptr()),
    Ptr::new(c"p".as_ptr()),
    Ptr::new(c"f".as_ptr()),
    Ptr::new(c"a".as_ptr()),
    Ptr::new(c"z".as_ptr()),
    Ptr::new(c"y".as_ptr()),
]);

// We require that all three arrays have the same size.
const _: () =
    assert!(rt::len(BIG_SI_UNITS.p()) == rt::len(BIG_IEC_UNITS.p()), "SI and IEC unit arrays must be the same size");

const _: () = assert!(
    rt::len(SMALL_SI_UNITS.p()) == rt::len(BIG_SI_UNITS.p()),
    "Small SI and Big SI unit arrays must be the same size"
);

pub const UNITS_SIZE: isize = rt::len(BIG_SI_UNITS.p()) as isize;

pub unsafe fn to_exponent_and_mantissa(ret: Ptr<pair<string, isize>>, mut val: f64, precision: i32, one_k: f64) {
    rt::scoped!(string, mantissa = string::new());
    let mut exponent: isize = 0;
    if val < 0.0 {
        mantissa.assign_str_2(c"-".p());
        val = -val;
    } else {
        mantissa.clear();
    }
    // Adjust threshold so that it never excludes things which can't be rendered
    // in 'precision' digits.
    let adjusted_threshold: f64 = rt::max(1.0f64, 1.0 / pow(10.0, precision));
    let big_threshold = adjusted_threshold * one_k - 1.0;
    let small_threshold = adjusted_threshold;
    // Values in ]simple_threshold,small_threshold[ will be printed as-is
    let simple_threshold: f64 = 0.01;
    let format_mantissa = {
        let mantissa = mantissa.p();
        move |v: f64| {
            rt::temp!(t, string);
            mantissa.add_assign({
                str_format(t.p(), c"%g".p(), rt::va!(v));
                t.live()
            });
        }
    };
    // Positive powers
    if val > big_threshold {
        let mut scaled = val;
        let mut i: usize = 0;
        while i < rt::len(BIG_SI_UNITS.p()) {
            scaled /= one_k;
            if scaled <= big_threshold {
                format_mantissa(scaled);
                exponent = (i + 1) as isize;
                make_pair_2::<Ptr<string>, Ptr<isize>, _, _, _>(ret, mantissa.p(), exponent.p());
                return;
            }
            i += 1;
        }
        format_mantissa(val);
        exponent = 0;
        make_pair_2::<Ptr<string>, Ptr<isize>, _, _, _>(ret, mantissa.p(), exponent.p());
        return;
    }
    // Negative powers
    if val < small_threshold {
        if val < simple_threshold {
            let mut scaled = val;
            let mut i: usize = 0;
            while i < rt::len(SMALL_SI_UNITS.p()) {
                scaled *= one_k;
                if scaled >= small_threshold {
                    format_mantissa(scaled);
                    exponent = -((i + 1) as isize);
                    make_pair_2::<Ptr<string>, Ptr<isize>, _, _, _>(ret, mantissa.p(), exponent.p());
                    return;
                }
                i += 1;
            }
        }
        format_mantissa(val);
        exponent = 0;
        make_pair_2::<Ptr<string>, Ptr<isize>, _, _, _>(ret, mantissa.p(), exponent.p());
        return;
    }
    format_mantissa(val);
    exponent = 0;
    make_pair_2::<Ptr<string>, Ptr<isize>, _, _, _>(ret, mantissa.p(), exponent.p());
}

pub unsafe fn exponent_to_prefix(ret: Ptr<string>, exponent: isize, iec: bool) {
    if exponent == 0 {
        *ret.m() = string::new();
        return;
    }
    let index: isize = if exponent > 0 { exponent - 1 } else { exponent.wrapping_neg().wrapping_sub(1) };
    if index >= UNITS_SIZE {
        *ret.m() = string::new();
        return;
    }
    let array =
        (if exponent > 0 { if iec { BIG_IEC_UNITS.p() } else { BIG_SI_UNITS.p() } } else { SMALL_SI_UNITS.p() })
            .cast::<Ptr<i8>>();
    *ret.m() = string::with_value(*array.offset(index), rt::zeroed!(allocator<i8>));
}

pub unsafe fn to_binary_string_fully_specified(
    ret: Ptr<string>,
    value: f64,
    precision: i32,
    one_k: OneK,
    stringify_exponent: bool,
) {
    rt::object!(pair<string, isize>, parts = to_exponent_and_mantissa(value, precision, if one_k == Counter::IS1024 { 1024.0 } else { 1000.0 }));
    let mantissa = parts.first.p();
    let exponent = parts.second.p();
    if stringify_exponent {
        let factor = if one_k == Counter::IS1024 { 10i32 } else { 3i32 } as isize;
        str_format(
            ret,
            c"%s%s%i".p(),
            rt::va!(
                mantissa.c_str(),
                if one_k == Counter::IS1024 { c"*2^".p() } else { c"e".p() },
                (*exponent).wrapping_mul(factor) as i32
            ),
        );
        return;
    }
    rt::object!(string, t = exponent_to_prefix(*exponent, one_k == Counter::IS1024));
    add_copy_string(ret, mantissa, t);
}

pub unsafe fn str_format_imp(ret: Ptr<string>, msg: Ptr<i8>, args: Ptr<__va_list_tag>) {
    // we might need a second shot at this, so pre-emptivly make a copy
    let mut args_cp = rt::room!([__va_list_tag; 1]);
    rt::va_copy(args_cp.p().cast::<rt::VaList>(), args.cast::<rt::VaList>());
    // Use std::array for first attempt to avoid one memory allocation guess what
    // the size might be
    let local_buff = array::<i8, 256> { __elems: [0; 256] };
    // 2015-10-08: vsnprintf is used instead of snd::vsnprintf due to a limitation
    // in the android-ndk
    let ret_ =
        vsnprintf(local_buff.data_mut().raw(), local_buff.size_2(), msg.raw(), args_cp.p().raw() as *mut __va_list_tag);
    // handle empty expansion
    if ret_ == 0 {
        *ret.m() = string::new();
        return;
    }
    if (ret_ as usize) < local_buff.size_2() {
        *ret.m() = string::with_value(local_buff.data_mut(), rt::zeroed!(allocator<i8>));
        return;
    }
    // we did not provide a long enough buffer on our first attempt.
    // add 1 to size to account for null-byte in size cast to prevent overflow
    let size = (ret_ as usize).wrapping_add(1);
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        buff_ptr = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
            rt::operator_new_array(rt::array_size::<i8>(size, 0)).cast()
        )
    );
    // 2015-10-08: vsnprintf is used instead of snd::vsnprintf due to a limitation
    // in the android-ndk
    let mut args_cp2 = rt::room!([__va_list_tag; 1]);
    rt::va_copy(args_cp2.p().cast::<rt::VaList>(), args.cast::<rt::VaList>());
    vsnprintf(buff_ptr.get().raw(), size, msg.raw(), args_cp2.p().raw() as *mut __va_list_tag);
    *ret.m() = string::with_value(buff_ptr.get(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn human_readable_number(ret: Ptr<string>, n: f64, one_k: OneK, stringify_exponent: bool) {
    to_binary_string_fully_specified(ret, n, 1, one_k, stringify_exponent);
}

pub unsafe fn str_format(ret: Ptr<string>, format: Ptr<i8>, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    str_format_imp(ret, format, args.p().cast());
    let _tmp = rt::guard(ret);
    core::mem::forget(_tmp);
}

pub unsafe fn str_split(ret: Ptr<vector<string, allocator<string>>>, str_: Ptr<string>, delim: i8) {
    if str_.empty() {
        *ret.m() = vector::new();
        return;
    }
    *ret.m() = vector::new();
    let _ret = rt::guard(ret);
    let mut first: usize = 0;
    let mut next = str_.find_2(delim, 0);
    while next != usize::MAX {
        {
            rt::object!(string, t = str_.substr(first, next.wrapping_sub(first)));
            ret.push_back(t);
        }
        first = next.wrapping_add(1);
        next = str_.find_2(delim, first);
    }
    {
        rt::object!(string, t = str_.substr(first, usize::MAX));
        ret.push_back(t);
    }
    core::mem::forget(_ret);
}
