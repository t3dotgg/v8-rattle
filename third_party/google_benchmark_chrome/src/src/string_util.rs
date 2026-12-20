// From third_party/google_benchmark_chrome/src/src/string_util.cc, third_party/google_benchmark_chrome/src/src/string_util.h

use crate::builtin::__va_list_tag;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::src::copies::lib::array::array_i8_256;
use crate::src::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8_string_ref;
use crate::test_::benchmarks::cpp::copies::lib::__utility::pair::{
    get_0_string_isize, get_1_string_isize, make_pair_string_ref_isize_ref, pair_string_isize,
};
use crate::test_::common::copies::lib::__math::exponential_functions::pow_f64_i32_0;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, Counter_OneK};

// kilo, Mega, Giga, Tera, Peta, Exa, Zetta, Yotta.
pub static kBigSIUnits: rt::Const<[*const i8; 8]> = rt::Const::new([
    c"k".as_ptr(),
    c"M".as_ptr(),
    c"G".as_ptr(),
    c"T".as_ptr(),
    c"P".as_ptr(),
    c"E".as_ptr(),
    c"Z".as_ptr(),
    c"Y".as_ptr(),
]);

// Kibi, Mebi, Gibi, Tebi, Pebi, Exbi, Zebi, Yobi.
pub static kBigIECUnits: rt::Const<[*const i8; 8]> = rt::Const::new([
    c"Ki".as_ptr(),
    c"Mi".as_ptr(),
    c"Gi".as_ptr(),
    c"Ti".as_ptr(),
    c"Pi".as_ptr(),
    c"Ei".as_ptr(),
    c"Zi".as_ptr(),
    c"Yi".as_ptr(),
]);

// milli, micro, nano, pico, femto, atto, zepto, yocto.
pub static kSmallSIUnits: rt::Const<[*const i8; 8]> = rt::Const::new([
    c"m".as_ptr(),
    c"u".as_ptr(),
    c"n".as_ptr(),
    c"p".as_ptr(),
    c"f".as_ptr(),
    c"a".as_ptr(),
    c"z".as_ptr(),
    c"y".as_ptr(),
]);

pub const kUnitsSize: isize = size_of::<[i8; 8]>() as isize;

pub unsafe fn ToExponentAndMantissa(ret: *mut pair_string_isize, mut val: f64, precision: i32, one_k: f64) {
    let mut mantissa = rt::room!(string);
    string::ctor(&raw mut mantissa);
    let _mantissa = rt::guard(&raw mut mantissa);
    let mut exponent: isize = 0;
    if val < 0.0 {
        string::op_assign_i8_ptr(&raw mut mantissa, c"-".as_ptr());
        val = -val;
    } else {
        string::clear(&raw mut mantissa);
    }
    // Adjust threshold so that it never excludes things which can't be rendered
    // in 'precision' digits.
    let adjusted_threshold: f64 = rt::max(1.0f64, 1.0 / pow_f64_i32_0(10.0, precision));
    let big_threshold: f64 = adjusted_threshold * one_k - 1.0;
    let small_threshold = adjusted_threshold;
    // Values in ]simple_threshold,small_threshold[ will be printed as-is
    let simple_threshold: f64 = 0.01;
    let format_mantissa = ToExponentAndMantissa_Lambda { mantissa: &raw mut mantissa };
    // Positive powers
    if val > big_threshold {
        let mut scaled = val;
        let mut i: usize = 0;
        while i < size_of::<[i8; 8]>() {
            scaled /= one_k;
            if scaled <= big_threshold {
                ToExponentAndMantissa_Lambda::call(&raw const format_mantissa, scaled);
                exponent = i.wrapping_add(1) as isize;
                make_pair_string_ref_isize_ref(ret, &raw mut mantissa, &raw mut exponent);
                return;
            }
            i = i.wrapping_add(1);
        }
        ToExponentAndMantissa_Lambda::call(&raw const format_mantissa, val);
        exponent = 0;
        make_pair_string_ref_isize_ref(ret, &raw mut mantissa, &raw mut exponent);
        return;
    }
    // Negative powers
    if val < small_threshold {
        if val < simple_threshold {
            let mut scaled = val;
            let mut i: usize = 0;
            while i < size_of::<[i8; 8]>() {
                scaled *= one_k;
                if scaled >= small_threshold {
                    ToExponentAndMantissa_Lambda::call(&raw const format_mantissa, scaled);
                    exponent = (i.wrapping_add(1) as isize).wrapping_neg();
                    make_pair_string_ref_isize_ref(ret, &raw mut mantissa, &raw mut exponent);
                    return;
                }
                i = i.wrapping_add(1);
            }
        }
        ToExponentAndMantissa_Lambda::call(&raw const format_mantissa, val);
        exponent = 0;
        make_pair_string_ref_isize_ref(ret, &raw mut mantissa, &raw mut exponent);
        return;
    }
    ToExponentAndMantissa_Lambda::call(&raw const format_mantissa, val);
    exponent = 0;
    make_pair_string_ref_isize_ref(ret, &raw mut mantissa, &raw mut exponent);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToExponentAndMantissa_Lambda {
    pub mantissa: *mut string,
}

impl ToExponentAndMantissa_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f64) {
        {
            rt::temp!(t_1, string);
            string::op_add_assign_string_ref((*this).mantissa, {
                StrFormat(t_1.p(), c"%g".as_ptr(), rt::va!(v));
                t_1.live()
            })
        };
    }
}

pub unsafe fn ExponentToPrefix(ret: *mut string, exponent: isize, iec: bool) {
    if exponent == 0 {
        string::ctor(ret);
        return;
    }
    let index: isize = if exponent > 0 { exponent.wrapping_sub(1) } else { exponent.wrapping_neg().wrapping_sub(1) };
    if index >= kUnitsSize {
        string::ctor(ret);
        return;
    }
    let array = if exponent > 0 { if iec { kBigIECUnits.p() } else { kBigSIUnits.p() } } else { kSmallSIUnits.p() }
        as *const *const i8;
    string::ctor_0(ret, *array.offset(index), rt::zeroed!(allocator_i8));
}

pub unsafe fn ToBinaryStringFullySpecified(
    ret: *mut string,
    value: f64,
    precision: i32,
    one_k: Counter_OneK,
    stringify_exponent: bool,
) {
    let mut parts = rt::room!(pair_string_isize);
    ToExponentAndMantissa(
        &raw mut parts,
        value,
        precision,
        if one_k as i32 == Counter::kIs1024 as i32 { 1024.0 } else { 1000.0 },
    );
    let unused_ = rt::guard(&raw mut parts);
    let mantissa: *mut string = get_0_string_isize(&raw mut parts);
    let exponent: *mut isize = get_1_string_isize(&raw mut parts);
    if stringify_exponent {
        let factor = if one_k as i32 == Counter::kIs1024 as i32 { 10i32 } else { 3i32 } as isize;
        StrFormat(
            ret,
            c"%s%s%i".as_ptr(),
            rt::va!(
                string::c_str(mantissa),
                if one_k as i32 == Counter::kIs1024 as i32 { c"*2^".as_ptr() } else { c"e".as_ptr() },
                (*exponent).wrapping_mul(factor) as i32
            ),
        );
        return;
    }
    {
        rt::temp!(t_1, string);
        ExponentToPrefix(t_1.p(), *exponent, one_k as i32 == Counter::kIs1024 as i32);
        op_add_i8_char_traits_i8_allocator_i8_string_ref(ret, mantissa, t_1.live());
    }
}

pub unsafe fn StrFormatImp(ret: *mut string, msg: *const i8, args: *mut __va_list_tag) {
    // we might need a second shot at this, so pre-emptivly make a copy
    let mut args_cp = rt::room!([__va_list_tag; 1]);
    rt::va_copy(&raw mut args_cp as *mut rt::VaList, args as *mut rt::VaList);
    // Use std::array for first attempt to avoid one memory allocation guess what
    // the size might be
    let mut local_buff = array_i8_256 { __elems_: [0; 256] };
    // 2015-10-08: vsnprintf is used instead of snd::vsnprintf due to a limitation
    // in the android-ndk
    let ret_ = vsnprintf(
        array_i8_256::data(&raw mut local_buff),
        array_i8_256::size(&raw const local_buff),
        msg,
        &raw mut args_cp as *mut __va_list_tag,
    );
    // handle empty expansion
    if ret_ == 0 {
        string::ctor(ret);
        return;
    }
    if (ret_ as usize) < array_i8_256::size(&raw const local_buff) {
        string::ctor_0(ret, array_i8_256::data(&raw mut local_buff), rt::zeroed!(allocator_i8));
        return;
    }
    // we did not provide a long enough buffer on our first attempt.
    // add 1 to size to account for null-byte in size cast to prevent overflow
    let size: usize = (ret_ as usize).wrapping_add(1);
    let mut buff_ptr = unique_ptr_i8_array::new_i8_ptr_496f(rt::operator_new(rt::array_size::<i8>(size, 0)) as *mut i8);
    let _buff_ptr = rt::guard(&raw mut buff_ptr);
    // 2015-10-08: vsnprintf is used instead of snd::vsnprintf due to a limitation
    // in the android-ndk
    let mut args_cp2 = rt::room!([__va_list_tag; 1]);
    rt::va_copy(&raw mut args_cp2 as *mut rt::VaList, args as *mut rt::VaList);
    vsnprintf(buff_ptr.get(), size, msg, &raw mut args_cp2 as *mut __va_list_tag);
    string::ctor_0(ret, buff_ptr.get(), rt::zeroed!(allocator_i8));
}

pub unsafe fn HumanReadableNumber(ret: *mut string, n: f64, one_k: Counter_OneK, stringify_exponent: bool) {
    ToBinaryStringFullySpecified(ret, n, 1, one_k, stringify_exponent);
}

pub unsafe fn StrFormat(ret: *mut string, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    StrFormatImp(ret, format, &raw mut args as *mut __va_list_tag);
    let _tmp = rt::guard(ret);
    _tmp.forget();
}

pub unsafe fn StrSplit(ret: *mut vector_string, str_: *const string, delim: i8) {
    if string::empty(str_) {
        *ret = vector_string::__Cr_new_5aa64();
        return;
    }
    *ret = vector_string::__Cr_new_5aa64();
    let _ret = rt::guard(ret);
    let mut first: usize = 0;
    let mut next = string::find(str_, delim, 0);
    while next != usize::MAX {
        {
            rt::temp!(t_1, string);
            string::substr(t_1.p(), str_, first, next.wrapping_sub(first));
            vector_string::__Cr_push_back_string_ref_206d1(ret, t_1.live());
        }
        first = next.wrapping_add(1);
        next = string::find(str_, delim, first);
    }
    {
        rt::temp!(t_2, string);
        string::substr(t_2.p(), str_, first, usize::MAX);
        vector_string::__Cr_push_back_string_ref_206d1(ret, t_2.live());
    }
    _ret.forget();
}

#[inline]
pub unsafe fn StrCatImp(out: *mut ostream) -> *mut ostream { out }

#[inline]
pub unsafe fn benchmark_StrCatImp_i8_array_ref_ostream_ref_i8_array_ref_27_47c6a(
    out: *mut ostream,
    f: *const [i8; 15],
) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    StrCatImp(out)
}

#[inline]
pub unsafe fn benchmark_StrCatImp_i8_array_ref_ostream_ref_i8_array_ref_27_56ac2(
    out: *mut ostream,
    f: *const [i8; 26],
) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    StrCatImp(out)
}

#[inline]
pub unsafe fn StrCatImp_i8_array_ref_5fe4(
    out: *mut ostream,
    f: *const [i8; 28],
    rest: *mut i32,
    rest_4: *const [i8; 26],
) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    StrCatImp_i32_ref_i8_array_ref(out, *rest, rest_4)
}

#[inline]
pub unsafe fn benchmark_StrCatImp_i8_array_ref_ostream_ref_i8_array_ref_27_fdebb(
    out: *mut ostream,
    f: *const [i8; 2],
) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    StrCatImp(out)
}

#[inline]
pub unsafe fn benchmark_StrCatImp_i8_array_ref_ostream_ref_i8_array_ref_27_ab5db(
    out: *mut ostream,
    f: *const [i8; 5],
) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    StrCatImp(out)
}

#[inline]
pub unsafe fn StrCatImp_i8_array_ref_i32_i8_array_ref(
    out: *mut ostream,
    f: *const [i8; 6],
    rest: *mut i32,
    rest_4: *const [i8; 2],
) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    StrCatImp_i32_i8_array_ref(out, *rest, rest_4)
}

#[inline]
pub unsafe fn benchmark_StrCatImp_i8_array_ref_ostream_ref_i8_array_ref_27_c2473(
    out: *mut ostream,
    f: *const [i8; 6],
) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    StrCatImp(out)
}

#[inline]
pub unsafe fn StrCatImp_i32_ref_i8_array_ref(out: *mut ostream, f: i32, rest: *const [i8; 26]) -> *mut ostream {
    ostream::op_shl_i32(out, f);
    benchmark_StrCatImp_i8_array_ref_ostream_ref_i8_array_ref_27_56ac2(out, rest)
}

#[inline]
pub unsafe fn StrCatImp_i32_i8_array_ref(out: *mut ostream, f: i32, rest: *const [i8; 2]) -> *mut ostream {
    ostream::op_shl_i32(out, f);
    benchmark_StrCatImp_i8_array_ref_ostream_ref_i8_array_ref_27_fdebb(out, rest)
}

#[inline]
pub unsafe fn benchmark_StrCatImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_27_7a490(
    out: *mut ostream,
    f: *mut string,
    rest: *const [i8; 15],
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(out, f);
    benchmark_StrCatImp_i8_array_ref_ostream_ref_i8_array_ref_27_47c6a(out, rest)
}

#[inline]
pub unsafe fn benchmark_StrCatImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_27_4af7c(
    out: *mut ostream,
    f: *mut string,
    rest: *const [i8; 5],
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(out, f);
    benchmark_StrCatImp_i8_array_ref_ostream_ref_i8_array_ref_27_ab5db(out, rest)
}

#[inline]
pub unsafe fn StrCatImp_string_ref_ed34(
    out: *mut ostream,
    f: *mut string,
    rest: *const [i8; 6],
    rest_4: *mut i32,
    rest_5: *const [i8; 2],
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(out, f);
    StrCatImp_i8_array_ref_i32_i8_array_ref(out, rest, rest_4, rest_5)
}

#[inline]
pub unsafe fn benchmark_StrCatImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_27_34f9c(
    out: *mut ostream,
    f: *mut string,
    rest: *const [i8; 6],
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(out, f);
    benchmark_StrCatImp_i8_array_ref_ostream_ref_i8_array_ref_27_c2473(out, rest)
}

#[inline]
pub unsafe fn StrCat_i8_array_ref_b779(
    ret: *mut string,
    args: *const [i8; 28],
    args_2: *mut i32,
    args_3: *const [i8; 26],
) {
    rt::large!(ss, ostringstream);
    ostringstream::ctor(ss);
    let _ss = rt::guard(ss);
    StrCatImp_i8_array_ref_5fe4(ss as *mut ostream, args, args_2, args_3);
    ostringstream::str__const(ret, ss);
}

#[inline]
pub unsafe fn benchmark_StrCat_string_ref_i8_array_ref_string_ref_i8_array_ref_33_dfd22(
    ret: *mut string,
    args: *mut string,
    args_2: *const [i8; 15],
) {
    rt::large!(ss, ostringstream);
    ostringstream::ctor(ss);
    let _ss = rt::guard(ss);
    benchmark_StrCatImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_27_7a490(
        ss as *mut ostream,
        args,
        args_2,
    );
    ostringstream::str__const(ret, ss);
}

#[inline]
pub unsafe fn benchmark_StrCat_string_ref_i8_array_ref_string_ref_i8_array_ref_33_4d9db(
    ret: *mut string,
    args: *mut string,
    args_2: *const [i8; 5],
) {
    rt::large!(ss, ostringstream);
    ostringstream::ctor(ss);
    let _ss = rt::guard(ss);
    benchmark_StrCatImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_27_4af7c(
        ss as *mut ostream,
        args,
        args_2,
    );
    ostringstream::str__const(ret, ss);
}

#[inline]
pub unsafe fn StrCat_string_ref_f308(
    ret: *mut string,
    args: *mut string,
    args_2: *const [i8; 6],
    args_3: *mut i32,
    args_4: *const [i8; 2],
) {
    rt::large!(ss, ostringstream);
    ostringstream::ctor(ss);
    let _ss = rt::guard(ss);
    StrCatImp_string_ref_ed34(ss as *mut ostream, args, args_2, args_3, args_4);
    ostringstream::str__const(ret, ss);
}

#[inline]
pub unsafe fn benchmark_StrCat_string_ref_i8_array_ref_string_ref_i8_array_ref_33_13545(
    ret: *mut string,
    args: *mut string,
    args_2: *const [i8; 6],
) {
    rt::large!(ss, ostringstream);
    ostringstream::ctor(ss);
    let _ss = rt::guard(ss);
    benchmark_StrCatImp_string_ref_i8_array_ref_ostream_ref_string_ref_i8_array_ref_27_34f9c(
        ss as *mut ostream,
        args,
        args_2,
    );
    ostringstream::str__const(ret, ss);
}
