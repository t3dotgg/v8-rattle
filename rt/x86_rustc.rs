//! For rustc, what `x86.rt` has for Rattle: Rust's own functions, which are the real instructions, behind the same names and types.

#![allow(non_camel_case_types)]

use crate::Vector;
use core::arch::x86_64 as arch;

pub type __m64 = Vector<i64, 1>;
pub type __m128i = Vector<i64, 2>;
pub type __m128 = Vector<f32, 4>;
pub type __m128d = Vector<f64, 2>;
pub type __m256i = Vector<i64, 4>;
pub type __m256 = Vector<f32, 8>;
pub type __m256d = Vector<f64, 4>;

type i8x16 = Vector<i8, 16>;
type i16x8 = Vector<i16, 8>;
type i32x4 = Vector<i32, 4>;
type i64x2 = Vector<i64, 2>;
type f32x4 = Vector<f32, 4>;
type f64x2 = Vector<f64, 2>;
type i8x32 = Vector<i8, 32>;
type i16x16 = Vector<i16, 16>;
type i32x8 = Vector<i32, 8>;
type i64x4 = Vector<i64, 4>;
type f32x8 = Vector<f32, 8>;
type f64x4 = Vector<f64, 4>;

/// The same bytes as another type.
#[inline(always)]
unsafe fn to<From: Copy, To: Copy>(from: From) -> To {
    core::mem::transmute_copy::<From, To>(&from)
}

/// Rust's functions by their signature.
macro_rules! native {
    ($($args:tt -> $R:ty { $($name:ident)* })*) => { $($( native!(@ $name $args $R); )*)* };
    (@ $name:ident ($($a:ident: $A:ty),*) $R:ty) => {
        #[inline(always)]
        pub unsafe fn $name($($a: $A),*) -> $R {
            to(arch::$name($(to($a)),*))
        }
    };
}

native! {
    (a: __m128i, b: __m128i) -> __m128i {
        _mm_add_epi8 _mm_add_epi16 _mm_add_epi32 _mm_add_epi64 _mm_adds_epi8 _mm_adds_epi16 _mm_adds_epu8 _mm_adds_epu16 _mm_sub_epi8 _mm_sub_epi16
        _mm_sub_epi32 _mm_sub_epi64 _mm_subs_epi8 _mm_subs_epi16 _mm_subs_epu8 _mm_subs_epu16 _mm_mullo_epi16 _mm_mullo_epi32 _mm_mulhi_epi16 _mm_mulhi_epu16
        _mm_mulhrs_epi16 _mm_mul_epi32 _mm_mul_epu32 _mm_madd_epi16 _mm_maddubs_epi16 _mm_sad_epu8 _mm_avg_epu8 _mm_avg_epu16 _mm_max_epi8 _mm_max_epi16
        _mm_max_epi32 _mm_max_epu8 _mm_max_epu16 _mm_max_epu32 _mm_min_epi8 _mm_min_epi16 _mm_min_epi32 _mm_min_epu8 _mm_min_epu16 _mm_min_epu32 _mm_and_si128
        _mm_or_si128 _mm_xor_si128 _mm_andnot_si128 _mm_cmpeq_epi8 _mm_cmpeq_epi16 _mm_cmpeq_epi32 _mm_cmpeq_epi64 _mm_cmpgt_epi8 _mm_cmpgt_epi16
        _mm_cmpgt_epi32 _mm_cmpgt_epi64 _mm_cmplt_epi8 _mm_cmplt_epi16 _mm_cmplt_epi32 _mm_sign_epi8 _mm_sign_epi16 _mm_sign_epi32 _mm_hadd_epi16 _mm_hadd_epi32
        _mm_hsub_epi16 _mm_hsub_epi32 _mm_hadds_epi16 _mm_hsubs_epi16 _mm_shuffle_epi8 _mm_unpacklo_epi8 _mm_unpacklo_epi16 _mm_unpacklo_epi32
        _mm_unpacklo_epi64 _mm_unpackhi_epi8 _mm_unpackhi_epi16 _mm_unpackhi_epi32 _mm_unpackhi_epi64 _mm_packs_epi16 _mm_packs_epi32 _mm_packus_epi16
        _mm_packus_epi32 _mm_sll_epi16 _mm_sll_epi32 _mm_sll_epi64 _mm_srl_epi16 _mm_srl_epi32 _mm_srl_epi64 _mm_sra_epi16 _mm_sra_epi32
    }
    (a: __m128i) -> __m128i {
        _mm_abs_epi8 _mm_abs_epi16 _mm_abs_epi32 _mm_move_epi64 _mm_minpos_epu16 _mm_broadcastb_epi8 _mm_broadcastw_epi16 _mm_broadcastd_epi32
        _mm_broadcastq_epi64 _mm_cvtepi8_epi16 _mm_cvtepi8_epi32 _mm_cvtepi8_epi64 _mm_cvtepi16_epi32 _mm_cvtepi16_epi64 _mm_cvtepi32_epi64 _mm_cvtepu8_epi16
        _mm_cvtepu8_epi32 _mm_cvtepu8_epi64 _mm_cvtepu16_epi32 _mm_cvtepu16_epi64 _mm_cvtepu32_epi64
    }
    (a: __m128i, b: __m128i, c: __m128i) -> __m128i { _mm_blendv_epi8 }
    (a: __m128i) -> i32 { _mm_movemask_epi8 _mm_cvtsi128_si32 _mm_test_all_ones }
    (a: __m128i) -> i64 { _mm_cvtsi128_si64 _mm_cvtsi128_si64x }
    (a: __m128i, b: __m128i) -> i32 { _mm_testz_si128 _mm_testc_si128 _mm_testnzc_si128 _mm_test_all_zeros }
    (a: __m128i) -> __m128 { _mm_castsi128_ps _mm_cvtepi32_ps }
    (a: __m128i) -> __m128d { _mm_castsi128_pd _mm_cvtepi32_pd }
    (a: __m128) -> __m128i { _mm_castps_si128 }
    (a: __m128d) -> __m128i { _mm_castpd_si128 }
    (a: __m128) -> __m128d { _mm_castps_pd }
    (a: __m128d) -> __m128 { _mm_castpd_ps }
    (a: __m128) -> i32 { _mm_movemask_ps }
    (a: __m128d) -> i32 { _mm_movemask_pd }
    (a: __m128, b: __m128) -> __m128 {
        _mm_add_ps _mm_sub_ps _mm_mul_ps _mm_div_ps _mm_min_ps _mm_max_ps _mm_and_ps _mm_or_ps _mm_xor_ps _mm_andnot_ps _mm_cmpeq_ps _mm_cmpneq_ps _mm_cmplt_ps
        _mm_cmple_ps _mm_cmpgt_ps _mm_cmpge_ps _mm_unpacklo_ps _mm_unpackhi_ps
    }
    (a: __m128d, b: __m128d) -> __m128d {
        _mm_add_pd _mm_sub_pd _mm_mul_pd _mm_div_pd _mm_min_pd _mm_max_pd _mm_and_pd _mm_or_pd _mm_xor_pd _mm_andnot_pd _mm_cmpeq_pd _mm_cmpneq_pd _mm_cmplt_pd
        _mm_cmple_pd _mm_cmpgt_pd _mm_cmpge_pd _mm_unpacklo_pd _mm_unpackhi_pd
    }
    (a: __m128, b: __m128, c: __m128) -> __m128 { _mm_blendv_ps }
    (a: __m128d, b: __m128d, c: __m128d) -> __m128d { _mm_blendv_pd }
    (a: __m256i, b: __m256i) -> __m256i {
        _mm256_add_epi8 _mm256_add_epi16 _mm256_add_epi32 _mm256_add_epi64 _mm256_adds_epi8 _mm256_adds_epi16 _mm256_adds_epu8 _mm256_adds_epu16 _mm256_sub_epi8
        _mm256_sub_epi16 _mm256_sub_epi32 _mm256_sub_epi64 _mm256_subs_epi8 _mm256_subs_epi16 _mm256_subs_epu8 _mm256_subs_epu16 _mm256_mullo_epi16
        _mm256_mullo_epi32 _mm256_mulhi_epi16 _mm256_mulhi_epu16 _mm256_mulhrs_epi16 _mm256_mul_epi32 _mm256_mul_epu32 _mm256_madd_epi16 _mm256_maddubs_epi16
        _mm256_sad_epu8 _mm256_avg_epu8 _mm256_avg_epu16 _mm256_max_epi8 _mm256_max_epi16 _mm256_max_epi32 _mm256_max_epu8 _mm256_max_epu16 _mm256_max_epu32
        _mm256_min_epi8 _mm256_min_epi16 _mm256_min_epi32 _mm256_min_epu8 _mm256_min_epu16 _mm256_min_epu32 _mm256_and_si256 _mm256_or_si256 _mm256_xor_si256
        _mm256_andnot_si256 _mm256_cmpeq_epi8 _mm256_cmpeq_epi16 _mm256_cmpeq_epi32 _mm256_cmpeq_epi64 _mm256_cmpgt_epi8 _mm256_cmpgt_epi16 _mm256_cmpgt_epi32
        _mm256_cmpgt_epi64 _mm256_sign_epi8 _mm256_sign_epi16 _mm256_sign_epi32 _mm256_hadd_epi16 _mm256_hadd_epi32 _mm256_hsub_epi16 _mm256_hsub_epi32
        _mm256_shuffle_epi8 _mm256_permutevar8x32_epi32 _mm256_unpacklo_epi8 _mm256_unpacklo_epi16 _mm256_unpacklo_epi32 _mm256_unpacklo_epi64
        _mm256_unpackhi_epi8 _mm256_unpackhi_epi16 _mm256_unpackhi_epi32 _mm256_unpackhi_epi64 _mm256_packs_epi16 _mm256_packs_epi32 _mm256_packus_epi16
        _mm256_packus_epi32
    }
    (a: __m256i) -> __m256i { _mm256_abs_epi8 _mm256_abs_epi16 _mm256_abs_epi32 }
    (a: __m128i) -> __m256i {
        _mm256_cvtepi8_epi16 _mm256_cvtepi8_epi32 _mm256_cvtepi8_epi64 _mm256_cvtepi16_epi32 _mm256_cvtepi16_epi64 _mm256_cvtepi32_epi64 _mm256_cvtepu8_epi16
        _mm256_cvtepu8_epi32 _mm256_cvtepu8_epi64 _mm256_cvtepu16_epi32 _mm256_cvtepu16_epi64 _mm256_cvtepu32_epi64 _mm256_broadcastb_epi8
        _mm256_broadcastw_epi16 _mm256_broadcastd_epi32 _mm256_broadcastq_epi64 _mm256_broadcastsi128_si256 _mm256_zextsi128_si256 _mm256_castsi128_si256
    }
    (a: __m256i, b: __m256i, c: __m256i) -> __m256i { _mm256_blendv_epi8 }
    (a: __m256i, count: __m128i) -> __m256i {
        _mm256_sll_epi16 _mm256_sll_epi32 _mm256_sll_epi64 _mm256_srl_epi16 _mm256_srl_epi32 _mm256_srl_epi64 _mm256_sra_epi16 _mm256_sra_epi32
    }
    (a: __m128i, b: __m128i) -> __m256i { _mm256_set_m128i }
    (a: __m256i) -> __m128i { _mm256_castsi256_si128 }
    (a: __m256i) -> i32 { _mm256_movemask_epi8 }
    (a: __m256i, b: __m256i) -> i32 { _mm256_testz_si256 }
    (a: __m256i) -> __m256 { _mm256_castsi256_ps }
    (a: __m256i) -> __m256d { _mm256_castsi256_pd }
    (a: __m256) -> __m256i { _mm256_castps_si256 }
    (a: __m256d) -> __m256i { _mm256_castpd_si256 }
    (a: __m256) -> i32 { _mm256_movemask_ps }
    (a: __m256d) -> i32 { _mm256_movemask_pd }
    (a: __m256, b: __m256) -> __m256 {
        _mm256_add_ps _mm256_sub_ps _mm256_mul_ps _mm256_div_ps _mm256_min_ps _mm256_max_ps _mm256_and_ps _mm256_or_ps _mm256_xor_ps _mm256_andnot_ps
    }
    (a: __m256d, b: __m256d) -> __m256d {
        _mm256_add_pd _mm256_sub_pd _mm256_mul_pd _mm256_div_pd _mm256_min_pd _mm256_max_pd _mm256_and_pd _mm256_or_pd _mm256_xor_pd _mm256_andnot_pd
    }
    (a: __m256) -> __m256d { _mm256_castps_pd }
    (a: __m256d) -> __m256 { _mm256_castpd_ps }
    () -> __m128i { _mm_setzero_si128 _mm_undefined_si128 }
    () -> __m128 { _mm_setzero_ps }
    () -> __m128d { _mm_setzero_pd }
    () -> __m256i { _mm256_setzero_si256 }
    () -> __m256 { _mm256_setzero_ps }
    () -> __m256d { _mm256_setzero_pd }
    (value: f32) -> __m128 { _mm_set_ss }
    (value: f64) -> __m128d { _mm_set_sd }
    (value: i32) -> __m128i { _mm_cvtsi32_si128 }
    (value: i64) -> __m128i { _mm_cvtsi64_si128 _mm_cvtsi64x_si128 }
    (a: __m128) -> f32 { _mm_cvtss_f32 }
    (a: __m128d) -> f64 { _mm_cvtsd_f64 }
    (from: *const __m128i) -> __m128i { _mm_load_si128 _mm_stream_load_si128 _mm_loadu_si128 _mm_lddqu_si128 _mm_loadl_epi64 }
    (at: *mut __m128i, value: __m128i) -> () { _mm_store_si128 _mm_stream_si128 _mm_storeu_si128 _mm_storel_epi64 }
    (from: *const f32) -> __m128 { _mm_load_ps _mm_loadu_ps _mm_load_ss }
    (at: *mut f32, value: __m128) -> () { _mm_store_ps _mm_storeu_ps _mm_store_ss }
    (from: *const f64) -> __m128d { _mm_load_pd _mm_loadu_pd _mm_load_sd }
    (at: *mut f64, value: __m128d) -> () { _mm_store_pd _mm_storeu_pd _mm_store_sd _mm_storel_pd }
    (from: *const __m256i) -> __m256i { _mm256_load_si256 _mm256_loadu_si256 _mm256_lddqu_si256 }
    (at: *mut __m256i, value: __m256i) -> () { _mm256_store_si256 _mm256_storeu_si256 }
    (from: *const f32) -> __m256 { _mm256_load_ps _mm256_loadu_ps }
    (at: *mut f32, value: __m256) -> () { _mm256_store_ps _mm256_storeu_ps }
    (from: *const f64) -> __m256d { _mm256_load_pd _mm256_loadu_pd }
    (at: *mut f64, value: __m256d) -> () { _mm256_store_pd _mm256_storeu_pd }
}

macro_rules! from_numbers {
    ($($V:ident $N:literal $T:ident: $splat:ident $set:ident($($high:ident)*) $setr:ident($($low:ident)*);)*) => { $(
        #[inline(always)]
        pub unsafe fn $splat(value: $T) -> $V {
            to([value; $N])
        }

        #[inline(always)]
        pub unsafe fn $set($($high: $T),*) -> $V {
            to([$($low),*])
        }

        #[inline(always)]
        pub unsafe fn $setr($($low: $T),*) -> $V {
            to([$($low),*])
        }
    )* };
}

from_numbers! {
    __m128i 16 i8: _mm_set1_epi8 _mm_set_epi8(p o n m l k j i h g f e d c b a) _mm_setr_epi8(a b c d e f g h i j k l m n o p);
    __m128i 8 i16: _mm_set1_epi16 _mm_set_epi16(h g f e d c b a) _mm_setr_epi16(a b c d e f g h);
    __m128i 4 i32: _mm_set1_epi32 _mm_set_epi32(d c b a) _mm_setr_epi32(a b c d);
    __m128i 2 i64: _mm_set1_epi64x _mm_set_epi64x(b a) _mm_setr_epi64x(a b);
    __m128 4 f32: _mm_set1_ps _mm_set_ps(d c b a) _mm_setr_ps(a b c d);
    __m128d 2 f64: _mm_set1_pd _mm_set_pd(b a) _mm_setr_pd(a b);
    __m256i 32 i8: _mm256_set1_epi8
        _mm256_set_epi8(F E D C B A z y x w v u t s r q p o n m l k j i h g f e d c b a) _mm256_setr_epi8(a b c d e f g h i j k l m n o p q r s t u v w x y z A B C D E F);
    __m256i 16 i16: _mm256_set1_epi16 _mm256_set_epi16(p o n m l k j i h g f e d c b a) _mm256_setr_epi16(a b c d e f g h i j k l m n o p);
    __m256i 8 i32: _mm256_set1_epi32 _mm256_set_epi32(h g f e d c b a) _mm256_setr_epi32(a b c d e f g h);
    __m256i 4 i64: _mm256_set1_epi64x _mm256_set_epi64x(d c b a) _mm256_setr_epi64x(a b c d);
    __m256 8 f32: _mm256_set1_ps _mm256_set_ps(h g f e d c b a) _mm256_setr_ps(a b c d e f g h);
    __m256d 4 f64: _mm256_set1_pd _mm256_set_pd(d c b a) _mm256_setr_pd(a b c d);
}

macro_rules! shifts {
    ($($name:ident $V:ident $by_vector:ident;)*) => { $(
        #[inline(always)]
        pub unsafe fn $name(a: $V, count: i32) -> $V {
            $by_vector(a, _mm_cvtsi32_si128(count))
        }
    )* };
}

shifts! {
    _mm_slli_epi16 __m128i _mm_sll_epi16;
    _mm_slli_epi32 __m128i _mm_sll_epi32;
    _mm_slli_epi64 __m128i _mm_sll_epi64;
    _mm_srli_epi16 __m128i _mm_srl_epi16;
    _mm_srli_epi32 __m128i _mm_srl_epi32;
    _mm_srli_epi64 __m128i _mm_srl_epi64;
    _mm_srai_epi16 __m128i _mm_sra_epi16;
    _mm_srai_epi32 __m128i _mm_sra_epi32;
    _mm256_slli_epi16 __m256i _mm256_sll_epi16;
    _mm256_slli_epi32 __m256i _mm256_sll_epi32;
    _mm256_slli_epi64 __m256i _mm256_sll_epi64;
    _mm256_srli_epi16 __m256i _mm256_srl_epi16;
    _mm256_srli_epi32 __m256i _mm256_srl_epi32;
    _mm256_srli_epi64 __m256i _mm256_srl_epi64;
    _mm256_srai_epi16 __m256i _mm256_sra_epi16;
    _mm256_srai_epi32 __m256i _mm256_sra_epi32;
}

/// Those with a number in the instruction.
macro_rules! by_number {
    ($($args:tt -> $R:ty { $($name:ident)* })*) => { $($( by_number!(@ $name $args $R); )*)* };
    (@ $name:ident ($($a:ident: $A:ty),*) $R:ty) => {
        #[inline(always)]
        pub unsafe fn $name<const N: i32>($($a: $A),*) -> $R {
            to(arch::$name::<N>($(to($a)),*))
        }
    };
}

by_number! {
    (a: __m128i) -> __m128i { _mm_slli_si128 _mm_srli_si128 _mm_bslli_si128 _mm_bsrli_si128 _mm_shuffle_epi32 _mm_shufflelo_epi16 _mm_shufflehi_epi16 }
    (a: __m128i, b: __m128i) -> __m128i { _mm_alignr_epi8 _mm_blend_epi16 _mm_blend_epi32 }
    (a: __m128) -> __m128 { _mm_round_ps }
    (a: __m128d) -> __m128d { _mm_round_pd }
    (a: __m128, b: __m128) -> __m128 { _mm_shuffle_ps _mm_blend_ps _mm_cmp_ps _mm_round_ss }
    (a: __m128d, b: __m128d) -> __m128d { _mm_shuffle_pd _mm_blend_pd _mm_cmp_pd _mm_round_sd }
    (a: __m128i) -> i32 { _mm_extract_epi8 _mm_extract_epi16 _mm_extract_epi32 }
    (a: __m128i) -> i64 { _mm_extract_epi64 }
    (a: __m128i, value: i32) -> __m128i { _mm_insert_epi8 _mm_insert_epi16 _mm_insert_epi32 }
    (a: __m128i, value: i64) -> __m128i { _mm_insert_epi64 }
    (a: __m256i) -> __m256i {
        _mm256_slli_si256 _mm256_srli_si256 _mm256_bslli_epi128 _mm256_bsrli_epi128 _mm256_shuffle_epi32 _mm256_shufflelo_epi16 _mm256_shufflehi_epi16 _mm256_permute4x64_epi64
    }
    (a: __m256i, b: __m256i) -> __m256i { _mm256_alignr_epi8 _mm256_blend_epi16 _mm256_blend_epi32 _mm256_permute2x128_si256 }
    (a: __m256i) -> __m128i { _mm256_extracti128_si256 }
    (a: __m256i, half: __m128i) -> __m256i { _mm256_inserti128_si256 }
    (a: __m256, b: __m256) -> __m256 { _mm256_cmp_ps }
    (a: __m256d, b: __m256d) -> __m256d { _mm256_cmp_pd }
}

macro_rules! single_lanes {
    ($($V:ident $T:ident $mask:literal $N:literal: $get:ident $Got:ident $set:ident $Given:ident;)*) => { $(
        #[inline(always)]
        pub unsafe fn $get(a: $V, at: i32) -> $Got {
            to::<_, [$T; $N]>(a)[(at & $mask) as usize] as $Got
        }

        #[inline(always)]
        pub unsafe fn $set(a: $V, value: $Given, at: i32) -> $V {
            let mut lanes: [$T; $N] = to(a);
            lanes[(at & $mask) as usize] = value as $T;
            to(lanes)
        }
    )* };
}

single_lanes! {
    i8x16 i8 15 16: __builtin_ia32_vec_ext_v16qi i8 __builtin_ia32_vec_set_v16qi i8;
    i16x8 i16 7 8: __builtin_ia32_vec_ext_v8hi i16 __builtin_ia32_vec_set_v8hi i16;
    i32x4 i32 3 4: __builtin_ia32_vec_ext_v4si i32 __builtin_ia32_vec_set_v4si i32;
    i64x2 i64 1 2: __builtin_ia32_vec_ext_v2di i64 __builtin_ia32_vec_set_v2di i64;
}

#[inline(always)]
pub unsafe fn _mm_set1_epi64(value: __m64) -> __m128i {
    _mm_set1_epi64x(to(value))
}

/// clang's take any pointer.
macro_rules! part_memory {
    ($($load:ident $store:ident $T:ident $N:literal;)*) => { $(
        #[inline(always)]
        pub unsafe fn $load(from: *const crate::c_void) -> __m128i {
            let mut lanes = [0 as $T; $N];
            lanes[0] = from.cast::<$T>().read_unaligned();
            to(lanes)
        }

        #[inline(always)]
        pub unsafe fn $store(at: *mut crate::c_void, value: __m128i) {
            at.cast::<$T>().write_unaligned(to::<_, [$T; $N]>(value)[0])
        }
    )* };
}

part_memory! {
    _mm_loadu_si64 _mm_storeu_si64 i64 2;
    _mm_loadu_si32 _mm_storeu_si32 i32 4;
    _mm_loadu_si16 _mm_storeu_si16 i16 8;
}

/// Sixteen characters as bytes, those above 255 as 255.
#[inline(always)]
pub unsafe fn narrow_characters(a: __m128i, b: __m128i) -> __m128i {
    let most = _mm_set1_epi16(255);
    _mm_packus_epi16(_mm_min_epu16(a, most), _mm_min_epu16(b, most))
}
