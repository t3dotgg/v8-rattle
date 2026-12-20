// From third_party/google_benchmark_chrome/src/src/string_util.cc, third_party/google_benchmark_chrome/src/src/string_util.h

use crate::builtin::__va_list_tag;
use crate::lib::array::array;
use crate::lib::memory::{UniquePtrArray_2, allocator};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::utility::{make_pair_string_ref, pair};
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::src::copies::lib::string::add_string_copy_string;
use crate::test_::common::copies::lib::math::pow;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, OneK};

#[inline]
pub unsafe fn str_cat_imp<const N: usize>(out: *mut ostream, f: *const [i8; N]) -> *mut ostream {
    print_str(out, f as *const i8);
    out
}

#[inline]
pub unsafe fn str_cat_imp_ostream<const N: usize, const M: usize>(
    out: *mut ostream,
    f: *const [i8; N],
    rest: *mut i32,
    rest_2: *const [i8; M],
) -> *mut ostream {
    print_str(out, f as *const i8);
    str_cat_imp_2::<M>(out, *rest, rest_2)
}

#[inline]
pub unsafe fn str_cat_imp_2<const N: usize>(out: *mut ostream, f: i32, rest: *const [i8; N]) -> *mut ostream {
    ostream::shl_i32(out, f);
    str_cat_imp::<N>(out, rest)
}

#[inline]
pub unsafe fn str_cat_imp_string<const N: usize>(
    out: *mut ostream,
    f: *mut string,
    rest: *const [i8; N],
) -> *mut ostream {
    print_string(out, f);
    str_cat_imp::<N>(out, rest)
}

#[inline]
pub unsafe fn str_cat_imp_i8(
    out: *mut ostream,
    f: *mut string,
    rest: *const [i8; 6],
    rest_2: *mut i32,
    rest_3: *const [i8; 2],
) -> *mut ostream {
    print_string(out, f);
    str_cat_imp_ostream::<6, 2>(out, rest, rest_2, rest_3)
}

#[inline]
pub unsafe fn str_cat_i8(ret: *mut string, args: *const [i8; 28], args_2: *mut i32, args_3: *const [i8; 26]) {
    rt::object!(ss = ostringstream::construct());
    str_cat_imp_ostream::<28, 26>(ss as *mut ostream, args, args_2, args_3);
    ostringstream::str(ret, ss);
}

#[inline]
pub unsafe fn str_cat<const N: usize>(ret: *mut string, args: *mut string, args_2: *const [i8; N]) {
    rt::object!(ss = ostringstream::construct());
    str_cat_imp_string::<N>(ss as *mut ostream, args, args_2);
    ostringstream::str(ret, ss);
}

#[inline]
pub unsafe fn str_cat_i32(
    ret: *mut string,
    args: *mut string,
    args_2: *const [i8; 6],
    args_3: *mut i32,
    args_4: *const [i8; 2],
) {
    rt::object!(ss = ostringstream::construct());
    str_cat_imp_i8(ss as *mut ostream, args, args_2, args_3, args_4);
    ostringstream::str(ret, ss);
}

/// kilo, Mega, Giga, Tera, Peta, Exa, Zetta, Yotta.
pub static BIG_SI_UNITS: rt::Const<[*const i8; 8]> = rt::Const::new([
    c"k".as_ptr(),
    c"M".as_ptr(),
    c"G".as_ptr(),
    c"T".as_ptr(),
    c"P".as_ptr(),
    c"E".as_ptr(),
    c"Z".as_ptr(),
    c"Y".as_ptr(),
]);

/// Kibi, Mebi, Gibi, Tebi, Pebi, Exbi, Zebi, Yobi.
pub static BIG_IEC_UNITS: rt::Const<[*const i8; 8]> = rt::Const::new([
    c"Ki".as_ptr(),
    c"Mi".as_ptr(),
    c"Gi".as_ptr(),
    c"Ti".as_ptr(),
    c"Pi".as_ptr(),
    c"Ei".as_ptr(),
    c"Zi".as_ptr(),
    c"Yi".as_ptr(),
]);

/// milli, micro, nano, pico, femto, atto, zepto, yocto.
pub static SMALL_SI_UNITS: rt::Const<[*const i8; 8]> = rt::Const::new([
    c"m".as_ptr(),
    c"u".as_ptr(),
    c"n".as_ptr(),
    c"p".as_ptr(),
    c"f".as_ptr(),
    c"a".as_ptr(),
    c"z".as_ptr(),
    c"y".as_ptr(),
]);

// We require that all three arrays have the same size.
const _: () =
    assert!(rt::len(BIG_SI_UNITS.p()) == rt::len(BIG_IEC_UNITS.p()), "SI and IEC unit arrays must be the same size");

const _: () = assert!(
    rt::len(SMALL_SI_UNITS.p()) == rt::len(BIG_SI_UNITS.p()),
    "Small SI and Big SI unit arrays must be the same size"
);

pub const UNITS_SIZE: isize = rt::len(BIG_SI_UNITS.p()) as isize;

pub unsafe fn to_exponent_and_mantissa(ret: *mut pair<string, isize>, mut val: f64, precision: i32, one_k: f64) {
    rt::scoped!(string, mantissa = string::new());
    let mut exponent: isize = 0;
    if val < 0.0 {
        string::assign_str_2(&raw mut mantissa, c"-".as_ptr());
        val = -val;
    } else {
        string::clear(&raw mut mantissa);
    }
    // Adjust threshold so that it never excludes things which can't be rendered
    // in 'precision' digits.
    let adjusted_threshold: f64 = rt::max(1.0f64, 1.0 / pow(10.0, precision));
    let big_threshold = adjusted_threshold * one_k - 1.0;
    let small_threshold = adjusted_threshold;
    // Values in ]simple_threshold,small_threshold[ will be printed as-is
    let simple_threshold: f64 = 0.01;
    let format_mantissa = {
        let mantissa = &raw mut mantissa;
        move |v: f64| {
            rt::temp!(t, string);
            string::add_assign(mantissa, {
                str_format(t.p(), c"%g".as_ptr(), rt::va!(v));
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
                make_pair_string_ref::<isize>(ret, &raw mut mantissa, &raw mut exponent);
                return;
            }
            i += 1;
        }
        format_mantissa(val);
        exponent = 0;
        make_pair_string_ref::<isize>(ret, &raw mut mantissa, &raw mut exponent);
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
                    make_pair_string_ref::<isize>(ret, &raw mut mantissa, &raw mut exponent);
                    return;
                }
                i += 1;
            }
        }
        format_mantissa(val);
        exponent = 0;
        make_pair_string_ref::<isize>(ret, &raw mut mantissa, &raw mut exponent);
        return;
    }
    format_mantissa(val);
    exponent = 0;
    make_pair_string_ref::<isize>(ret, &raw mut mantissa, &raw mut exponent);
}

pub unsafe fn exponent_to_prefix(ret: *mut string, exponent: isize, iec: bool) {
    if exponent == 0 {
        *ret = string::new();
        return;
    }
    let index: isize = if exponent > 0 { exponent - 1 } else { exponent.wrapping_neg().wrapping_sub(1) };
    if index >= UNITS_SIZE {
        *ret = string::new();
        return;
    }
    let array = if exponent > 0 { if iec { BIG_IEC_UNITS.p() } else { BIG_SI_UNITS.p() } } else { SMALL_SI_UNITS.p() }
        as *const *const i8;
    *ret = string::with_s(*array.offset(index), rt::zeroed!(allocator<i8>));
}

pub unsafe fn to_binary_string_fully_specified(
    ret: *mut string,
    value: f64,
    precision: i32,
    one_k: OneK,
    stringify_exponent: bool,
) {
    rt::object!(pair<string, isize>, parts = to_exponent_and_mantissa(value, precision, if one_k == Counter::IS1024 { 1024.0 } else { 1000.0 }));
    let mantissa = &raw mut (*parts).first;
    let exponent = &raw mut (*parts).second;
    if stringify_exponent {
        let factor = if one_k == Counter::IS1024 { 10i32 } else { 3i32 } as isize;
        str_format(
            ret,
            c"%s%s%i".as_ptr(),
            rt::va!(
                string::c_str(mantissa),
                if one_k == Counter::IS1024 { c"*2^".as_ptr() } else { c"e".as_ptr() },
                (*exponent).wrapping_mul(factor) as i32
            ),
        );
        return;
    }
    {
        rt::temp!(t, string);
        exponent_to_prefix(t.p(), *exponent, one_k == Counter::IS1024);
        add_string_copy_string(ret, mantissa, t.live());
    }
}

pub unsafe fn str_format_imp(ret: *mut string, msg: *const i8, args: *mut __va_list_tag) {
    // we might need a second shot at this, so pre-emptivly make a copy
    let mut args_cp = rt::room!([__va_list_tag; 1]);
    rt::va_copy(&raw mut args_cp as *mut rt::VaList, args as *mut rt::VaList);
    // Use std::array for first attempt to avoid one memory allocation guess what
    // the size might be
    let mut local_buff = array::<i8, 256> { __elems: [0; 256] };
    // 2015-10-08: vsnprintf is used instead of snd::vsnprintf due to a limitation
    // in the android-ndk
    let ret_ = vsnprintf(
        array::<i8, 256>::data_mut(&raw mut local_buff),
        array::<i8, 256>::size_2(&raw const local_buff),
        msg,
        &raw mut args_cp as *mut __va_list_tag,
    );
    // handle empty expansion
    if ret_ == 0 {
        *ret = string::new();
        return;
    }
    if (ret_ as usize) < array::<i8, 256>::size_2(&raw const local_buff) {
        *ret = string::with_s(array::<i8, 256>::data_mut(&raw mut local_buff), rt::zeroed!(allocator<i8>));
        return;
    }
    // we did not provide a long enough buffer on our first attempt.
    // add 1 to size to account for null-byte in size cast to prevent overflow
    let size = (ret_ as usize).wrapping_add(1);
    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, buff_ptr = UniquePtrArray_2::<[i8; 0], *mut i8>::with_ptr(rt::operator_new_array(rt::array_size::<i8>(size, 0)) as *mut i8));
    // 2015-10-08: vsnprintf is used instead of snd::vsnprintf due to a limitation
    // in the android-ndk
    let mut args_cp2 = rt::room!([__va_list_tag; 1]);
    rt::va_copy(&raw mut args_cp2 as *mut rt::VaList, args as *mut rt::VaList);
    vsnprintf(buff_ptr.get(), size, msg, &raw mut args_cp2 as *mut __va_list_tag);
    *ret = string::with_s(buff_ptr.get(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn human_readable_number(ret: *mut string, n: f64, one_k: OneK, stringify_exponent: bool) {
    to_binary_string_fully_specified(ret, n, 1, one_k, stringify_exponent);
}

pub unsafe fn str_format(ret: *mut string, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    str_format_imp(ret, format, &raw mut args as *mut __va_list_tag);
    let _tmp = rt::guard(ret);
    core::mem::forget(_tmp);
}

pub unsafe fn str_split(ret: *mut vector<string, allocator<string>>, str_: *const string, delim: i8) {
    if string::empty(str_) {
        *ret = vector::<string, allocator<string>>::new();
        return;
    }
    *ret = vector::<string, allocator<string>>::new();
    let _ret = rt::guard(ret);
    let mut first: usize = 0;
    let mut next = string::find_2(str_, delim, 0);
    while next != usize::MAX {
        {
            rt::temp!(t, string);
            string::substr(t.p(), str_, first, next.wrapping_sub(first));
            vector::<string, allocator<string>>::push_back(ret, t.live());
        }
        first = next.wrapping_add(1);
        next = string::find_2(str_, delim, first);
    }
    {
        rt::temp!(t, string);
        string::substr(t.p(), str_, first, usize::MAX);
        vector::<string, allocator<string>>::push_back(ret, t.live());
    }
    core::mem::forget(_ret);
}
