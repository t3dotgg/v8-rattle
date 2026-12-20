// From third_party/google_benchmark_chrome/src/src/string_util.cc, third_party/google_benchmark_chrome/src/src/string_util.h

use crate::builtin::__va_list_tag;
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__utility::pair::{make_pair_string_ref_T_525, pair_string_isize};
use crate::lib::__vector::vector::vector_string;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::src::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8_string_ref;
use crate::test_::common::copies::lib::__math::exponential_functions::pow_f64_i32_0;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::{Counter, Counter_OneK};

/// kilo, Mega, Giga, Tera, Peta, Exa, Zetta, Yotta.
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

/// Kibi, Mebi, Gibi, Tebi, Pebi, Exbi, Zebi, Yobi.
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

/// milli, micro, nano, pico, femto, atto, zepto, yocto.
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

// We require that all three arrays have the same size.
const _: () =
    assert!(rt::len(kBigSIUnits.p()) == rt::len(kBigIECUnits.p()), "SI and IEC unit arrays must be the same size");

const _: () = assert!(
    rt::len(kSmallSIUnits.p()) == rt::len(kBigSIUnits.p()),
    "Small SI and Big SI unit arrays must be the same size"
);

pub const kUnitsSize: isize = rt::len(kBigSIUnits.p()) as isize;

pub unsafe fn ToExponentAndMantissa(ret: *mut pair_string_isize, mut val: f64, precision: i32, one_k: f64) {
    rt::local!(mantissa, basic_string<i8>);
    <basic_string<i8>>::ctor(mantissa);
    let _mantissa = rt::guard(mantissa);
    let mut exponent: isize = 0;
    if val < 0.0 {
        <basic_string<i8>>::op_assign_i8_ptr(mantissa, c"-".as_ptr());
        val = -val;
    } else {
        <basic_string<i8>>::clear(mantissa);
    }
    // Adjust threshold so that it never excludes things which can't be rendered
    // in 'precision' digits.
    let adjusted_threshold: f64 = rt::max(1.0f64, 1.0 / pow_f64_i32_0(10.0, precision));
    let big_threshold = adjusted_threshold * one_k - 1.0;
    let small_threshold = adjusted_threshold;
    // Values in ]simple_threshold,small_threshold[ will be printed as-is
    let simple_threshold: f64 = 0.01;
    let format_mantissa = ToExponentAndMantissa_Lambda { mantissa };
    // Positive powers
    if val > big_threshold {
        let mut scaled = val;
        let mut i: usize = 0;
        while i < rt::len(kBigSIUnits.p()) {
            scaled /= one_k;
            if scaled <= big_threshold {
                ToExponentAndMantissa_Lambda::call(&raw const format_mantissa, scaled);
                exponent = (i + 1) as isize;
                make_pair_string_ref_T_525::<isize>(ret, mantissa, &raw mut exponent);
                return;
            }
            i += 1;
        }
        ToExponentAndMantissa_Lambda::call(&raw const format_mantissa, val);
        exponent = 0;
        make_pair_string_ref_T_525::<isize>(ret, mantissa, &raw mut exponent);
        return;
    }
    // Negative powers
    if val < small_threshold {
        if val < simple_threshold {
            let mut scaled = val;
            let mut i: usize = 0;
            while i < rt::len(kSmallSIUnits.p()) {
                scaled *= one_k;
                if scaled >= small_threshold {
                    ToExponentAndMantissa_Lambda::call(&raw const format_mantissa, scaled);
                    exponent = -((i + 1) as isize);
                    make_pair_string_ref_T_525::<isize>(ret, mantissa, &raw mut exponent);
                    return;
                }
                i += 1;
            }
        }
        ToExponentAndMantissa_Lambda::call(&raw const format_mantissa, val);
        exponent = 0;
        make_pair_string_ref_T_525::<isize>(ret, mantissa, &raw mut exponent);
        return;
    }
    ToExponentAndMantissa_Lambda::call(&raw const format_mantissa, val);
    exponent = 0;
    make_pair_string_ref_T_525::<isize>(ret, mantissa, &raw mut exponent);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToExponentAndMantissa_Lambda {
    pub mantissa: *mut basic_string<i8>,
}

impl ToExponentAndMantissa_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, v: f64) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::op_add_assign_string_ref((*this).mantissa, {
                StrFormat(t_1.p(), c"%g".as_ptr(), rt::va!(v));
                t_1.live()
            });
        }
    }
}

pub unsafe fn ExponentToPrefix(ret: *mut basic_string<i8>, exponent: isize, iec: bool) {
    if exponent == 0 {
        <basic_string<i8>>::ctor(ret);
        return;
    }
    let index: isize = if exponent > 0 { exponent - 1 } else { exponent.wrapping_neg().wrapping_sub(1) };
    if index >= kUnitsSize {
        <basic_string<i8>>::ctor(ret);
        return;
    }
    let array = if exponent > 0 { if iec { kBigIECUnits.p() } else { kBigSIUnits.p() } } else { kSmallSIUnits.p() }
        as *const *const i8;
    <basic_string<i8>>::ctor_0(ret, *array.offset(index), rt::zeroed!(allocator<i8>));
}

pub unsafe fn ToBinaryStringFullySpecified(
    ret: *mut basic_string<i8>,
    value: f64,
    precision: i32,
    one_k: Counter_OneK,
    stringify_exponent: bool,
) {
    rt::local!(parts, pair_string_isize);
    ToExponentAndMantissa(parts, value, precision, if one_k == Counter::kIs1024 { 1024.0 } else { 1000.0 });
    let _parts = rt::guard(parts);
    let mantissa = &raw mut (*parts).first;
    let exponent = &raw mut (*parts).second;
    if stringify_exponent {
        let factor = if one_k == Counter::kIs1024 { 10i32 } else { 3i32 } as isize;
        StrFormat(
            ret,
            c"%s%s%i".as_ptr(),
            rt::va!(
                <basic_string<i8>>::__Cr_c_str_const_e0295(mantissa),
                if one_k == Counter::kIs1024 { c"*2^".as_ptr() } else { c"e".as_ptr() },
                (*exponent).wrapping_mul(factor) as i32
            ),
        );
        return;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        ExponentToPrefix(t_1.p(), *exponent, one_k == Counter::kIs1024);
        op_add_i8_char_traits_i8_allocator_i8_string_ref(ret, mantissa, t_1.live());
    }
}

pub unsafe fn StrFormatImp(ret: *mut basic_string<i8>, msg: *const i8, args: *mut __va_list_tag) {
    // we might need a second shot at this, so pre-emptivly make a copy
    let mut args_cp = rt::room!([__va_list_tag; 1]);
    rt::va_copy(&raw mut args_cp as *mut rt::VaList, args as *mut rt::VaList);
    // Use std::array for first attempt to avoid one memory allocation guess what
    // the size might be
    let mut local_buff = __Cr_array_b7f31::<i8, 256> { __elems_: [0; 256] };
    // 2015-10-08: vsnprintf is used instead of snd::vsnprintf due to a limitation
    // in the android-ndk
    let ret_ = vsnprintf(
        __Cr_array_b7f31::<i8, 256>::data(&raw mut local_buff),
        __Cr_array_b7f31::<i8, 256>::__Cr_size_const_4e757(&raw const local_buff),
        msg,
        &raw mut args_cp as *mut __va_list_tag,
    );
    // handle empty expansion
    if ret_ == 0 {
        <basic_string<i8>>::ctor(ret);
        return;
    }
    if (ret_ as usize) < __Cr_array_b7f31::<i8, 256>::__Cr_size_const_4e757(&raw const local_buff) {
        <basic_string<i8>>::ctor_0(
            ret,
            __Cr_array_b7f31::<i8, 256>::data(&raw mut local_buff),
            rt::zeroed!(allocator<i8>),
        );
        return;
    }
    // we did not provide a long enough buffer on our first attempt.
    // add 1 to size to account for null-byte in size cast to prevent overflow
    let size = (ret_ as usize).wrapping_add(1);
    let mut buff_ptr = unique_ptr_i8_array::new_445(rt::operator_new(rt::array_size::<i8>(size, 0)) as *mut i8);
    let _buff_ptr = rt::guard(&raw mut buff_ptr);
    // 2015-10-08: vsnprintf is used instead of snd::vsnprintf due to a limitation
    // in the android-ndk
    let mut args_cp2 = rt::room!([__va_list_tag; 1]);
    rt::va_copy(&raw mut args_cp2 as *mut rt::VaList, args as *mut rt::VaList);
    vsnprintf(buff_ptr.get(), size, msg, &raw mut args_cp2 as *mut __va_list_tag);
    <basic_string<i8>>::ctor_0(ret, buff_ptr.get(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn HumanReadableNumber(ret: *mut basic_string<i8>, n: f64, one_k: Counter_OneK, stringify_exponent: bool) {
    ToBinaryStringFullySpecified(ret, n, 1, one_k, stringify_exponent);
}

pub unsafe fn StrFormat(ret: *mut basic_string<i8>, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    StrFormatImp(ret, format, &raw mut args as *mut __va_list_tag);
    let _tmp = rt::guard(ret);
    core::mem::forget(_tmp);
}

pub unsafe fn StrSplit(ret: *mut vector_string, str_: *const basic_string<i8>, delim: i8) {
    if <basic_string<i8>>::__Cr_empty_const_672c8(str_) {
        *ret = vector_string::new();
        return;
    }
    *ret = vector_string::new();
    let _ret = rt::guard(ret);
    let mut first: usize = 0;
    let mut next = <basic_string<i8>>::find(str_, delim, 0);
    while next != usize::MAX {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), str_, first, next.wrapping_sub(first));
            vector_string::__Cr_push_back_string_ref_206d1(ret, t_1.live());
        }
        first = next.wrapping_add(1);
        next = <basic_string<i8>>::find(str_, delim, first);
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_2.p(), str_, first, usize::MAX);
        vector_string::__Cr_push_back_string_ref_206d1(ret, t_2.live());
    }
    core::mem::forget(_ret);
}

#[inline]
pub unsafe fn StrCatImp<const N: usize>(out: *mut ostream, f: *const [i8; N]) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    out
}

#[inline]
pub unsafe fn StrCatImp_ostream_ref_i8_array_ref_i32_ref_i8_array_ref_2<const N: usize, const M: usize>(
    out: *mut ostream,
    f: *const [i8; N],
    rest: *mut i32,
    rest_4: *const [i8; M],
) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(out, f as *const i8);
    StrCatImp_ostream_ref_i32_ref_i8_array_ref_27::<M>(out, *rest, rest_4)
}

#[inline]
pub unsafe fn StrCatImp_ostream_ref_i32_ref_i8_array_ref_27<const N: usize>(
    out: *mut ostream,
    f: i32,
    rest: *const [i8; N],
) -> *mut ostream {
    ostream::op_shl_i32(out, f);
    StrCatImp::<N>(out, rest)
}

#[inline]
pub unsafe fn StrCatImp_string_ref<const N: usize>(
    out: *mut ostream,
    f: *mut basic_string<i8>,
    rest: *const [i8; N],
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(out, f);
    StrCatImp::<N>(out, rest)
}

#[inline]
pub unsafe fn StrCatImp_string_ref_ed34(
    out: *mut ostream,
    f: *mut basic_string<i8>,
    rest: *const [i8; 6],
    rest_4: *mut i32,
    rest_5: *const [i8; 2],
) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(out, f);
    StrCatImp_ostream_ref_i8_array_ref_i32_ref_i8_array_ref_2::<6, 2>(out, rest, rest_4, rest_5)
}

#[inline]
pub unsafe fn StrCat_i8_array_ref_b779(
    ret: *mut basic_string<i8>,
    args: *const [i8; 28],
    args_2: *mut i32,
    args_3: *const [i8; 26],
) {
    rt::local!(ss, ostringstream);
    ostringstream::ctor(ss);
    let _ss = rt::guard(ss);
    StrCatImp_ostream_ref_i8_array_ref_i32_ref_i8_array_ref_2::<28, 26>(ss as *mut ostream, args, args_2, args_3);
    ostringstream::str__const(ret, ss);
}

#[inline]
pub unsafe fn StrCat<const N: usize>(ret: *mut basic_string<i8>, args: *mut basic_string<i8>, args_2: *const [i8; N]) {
    rt::local!(ss, ostringstream);
    ostringstream::ctor(ss);
    let _ss = rt::guard(ss);
    StrCatImp_string_ref::<N>(ss as *mut ostream, args, args_2);
    ostringstream::str__const(ret, ss);
}

#[inline]
pub unsafe fn StrCat_string_ref_f308(
    ret: *mut basic_string<i8>,
    args: *mut basic_string<i8>,
    args_2: *const [i8; 6],
    args_3: *mut i32,
    args_4: *const [i8; 2],
) {
    rt::local!(ss, ostringstream);
    ostringstream::ctor(ss);
    let _ss = rt::guard(ss);
    StrCatImp_string_ref_ed34(ss as *mut ostream, args, args_2, args_3, args_4);
    ostringstream::str__const(ret, ss);
}
