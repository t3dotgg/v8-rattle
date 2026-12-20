// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::string_format::PrintArrayType;
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType, print_type};
use crate::src::zone::zone::Zone;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TypeParameterizedTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::generate_names;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::Types;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::type_parser;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::typer::WordOperationTyper;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTest<T> {
    pub base: TestWithNativeContextAndZone,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestVtable<T> {
    pub destroy: unsafe fn(*mut WordTyperTest<T>),
    pub delete: unsafe fn(*mut WordTyperTest<T>),
    pub set_up: unsafe fn(*mut WordTyperTest<T>),
    pub tear_down: unsafe fn(*mut WordTyperTest<T>),
    pub test_body: unsafe fn(*mut WordTyperTest<T>),
    pub setup: unsafe fn(*mut WordTyperTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTest<T> {
    pub base: TestWithNativeContextAndZone,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestVtable<T> {
    pub destroy: unsafe fn(*mut FloatTyperTest<T>),
    pub delete: unsafe fn(*mut FloatTyperTest<T>),
    pub set_up: unsafe fn(*mut FloatTyperTest<T>),
    pub tear_down: unsafe fn(*mut FloatTyperTest<T>),
    pub test_body: unsafe fn(*mut FloatTyperTest<T>),
    pub setup: unsafe fn(*mut FloatTyperTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Slices<T> {
    pub slices: vector<T, allocator<T>>,
}

impl<T: Copy> Slices<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<T, allocator<T>>::destroy(&raw mut (*this).slices); }

    #[inline]
    pub unsafe fn new(slices: initializer_list<T>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { slices: vector::<T, allocator<T>>::from_initializer_list(slices) }
    }
}

impl<T: Copy> rt::Destroy for Slices<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Slices<T>) { Slices::<T>::destroy(this) }
}

#[inline]
pub unsafe fn print_word32_type<const N: usize>(os: *mut ostream, slices: *const Slices<WordType<N>>) -> *mut ostream {
    print_str(os, c"Slices{".as_ptr());
    for s in rt::each(
        vector::<WordType<N>, allocator<WordType<N>>>::begin(&raw const (*slices).slices).__i,
        vector::<WordType<N>, allocator<WordType<N>>>::end(&raw const (*slices).slices).__i,
    ) {
        print_str(print_type(os, s as *const Type), c", ".as_ptr());
    }
    print_str(os, c"}".as_ptr())
}

impl<const N: usize> PrintArrayType<*const Slices<WordType<N>>, WordType<N>> for *mut ostream {
    #[inline(always)]
    unsafe fn print_array_type(os: Self, slices: *const Slices<WordType<N>>) -> Self {
        print_word32_type::<N>(os, slices)
    }
}

/// We define operator<= here for Type so that we can use gtest's EXPECT_LE to
/// check for subtyping and have the default printing.
#[inline]
pub unsafe fn le(lhs: *const Type, rhs: *const Type) -> bool { Type::is_subtype_of(lhs, rhs) }

pub trait IsSubtypeOf: Sized {
    unsafe fn is_subtype_of(this: *const Self, other: *const Self) -> bool;
}

#[inline]
pub unsafe fn le_slices<const N: usize>(lhs: *const Slices<WordType<N>>, rhs: *const WordType<N>) -> bool
where
    WordType<N>: IsSubtypeOf,
{
    for s in rt::each(
        vector::<WordType<N>, allocator<WordType<N>>>::begin(&raw const (*lhs).slices).__i,
        vector::<WordType<N>, allocator<WordType<N>>>::end(&raw const (*lhs).slices).__i,
    ) {
        if !<WordType<N> as IsSubtypeOf>::is_subtype_of(s, rhs) {
            return false;
        }
    }
    true
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestAddTest<gtest_TypeParam_> {
    pub base: WordTyperTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub static GTEST_WORD_TYPER_TEST_ADD_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_word_typer_test_add_registered() {
    *GTEST_WORD_TYPER_TEST_ADD_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<Types<Word32Type, Word64Type>>::register_str::<
            WordTyperTestAddTest<Word32Type>,
            WordTyperTestAddTest<Word64Type>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 76);
                t_2.live()
            },
            c"WordTyperTest".as_ptr(),
            c"Add".as_ptr(),
            0,
            {
                generate_names::<Word32Type, Word64Type>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
impl<const N: usize> WordTyperTestAddTestTestBodyClosure_3<WordType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, elements: initializer_list<T>) -> WordType<N>
    where
        SmallVector<T, 16>: rt::Destroy,
        WordOperationTyper<N>: FromElements<T, N>,
    {
        rt::temp!(t, SmallVector<T, 16>);
        <SmallVector<T, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(t.p(), elements, rt::zeroed::<allocator<T>>());
        <WordOperationTyper<N> as FromElements<T, N>>::from_elements(
            t.live(),
            TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone),
        )
    }
}

impl<const N: usize> WordTyperTestAddTestTestBodyClosure_2<WordType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, value: T) -> WordType<N>
    where
        WordType<N>: Constant<T>,
    {
        <WordType<N> as Constant<T>>::constant(value)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> WordTyperTestAddTestTestBodyClosure<WordType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, from: T, to: T) -> WordType<N>
    where
        WordType<N>: type_parser::Range<T>,
    {
        <WordType<N> as type_parser::Range<T>>::range(
            from,
            to,
            TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestAddTestTestBodyClosure_2<gtest_TypeParam_> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestAddTestTestBodyClosure_3<gtest_TypeParam_> {
    pub this_: *mut WordTyperTestAddTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestAddTestTestBodyClosure<gtest_TypeParam_> {
    pub this_: *mut WordTyperTestAddTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestAddTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut WordTyperTestAddTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut WordTyperTestAddTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut WordTyperTestAddTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut WordTyperTestAddTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut WordTyperTestAddTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut WordTyperTestAddTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub trait FromElements<T, const BITS: usize>: Sized {
    unsafe fn from_elements(elements: *mut SmallVector<T, 16>, zone: *mut Zone) -> WordType<BITS>;
}

pub trait Constant<T>: Sized {
    unsafe fn constant(constant: T) -> Self;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestWidenExponentialTest<gtest_TypeParam_> {
    pub base: WordTyperTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub static GTEST_WORD_TYPER_TEST_WIDEN_EXPONENTIAL_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_word_typer_test_widen_exponential_registered() {
    *GTEST_WORD_TYPER_TEST_WIDEN_EXPONENTIAL_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<Types<Word32Type, Word64Type>>::register_str::<
            WordTyperTestWidenExponentialTest<Word32Type>,
            WordTyperTestWidenExponentialTest<Word64Type>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 192);
                t_2.live()
            },
            c"WordTyperTest".as_ptr(),
            c"WidenExponential".as_ptr(),
            0,
            {
                generate_names::<Word32Type, Word64Type>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
impl<const N: usize> WordTyperTestWidenExponentialTestTestBodyClosure<WordType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, from: T, to: T) -> WordType<N>
    where
        WordType<N>: type_parser::Range<T>,
    {
        <WordType<N> as type_parser::Range<T>>::range(
            from,
            to,
            TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone),
        )
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> WordTyperTestWidenExponentialTestTestBodyClosure_2<WordType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, elements: initializer_list<T>) -> WordType<N>
    where
        SmallVector<T, 16>: rt::Destroy,
        WordOperationTyper<N>: FromElements<T, N>,
    {
        rt::temp!(t, SmallVector<T, 16>);
        <SmallVector<T, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(t.p(), elements, rt::zeroed::<allocator<T>>());
        <WordOperationTyper<N> as FromElements<T, N>>::from_elements(
            t.live(),
            TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone),
        )
    }
}

impl<const N: usize> WordTyperTestWidenExponentialTestTestBodyClosure_3<WordType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, value: T) -> WordType<N>
    where
        WordType<N>: Constant<T>,
    {
        <WordType<N> as Constant<T>>::constant(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestWidenExponentialTestTestBodyClosure_3<gtest_TypeParam_> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestWidenExponentialTestTestBodyClosure_2<gtest_TypeParam_> {
    pub this_: *mut WordTyperTestWidenExponentialTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestWidenExponentialTestTestBodyClosure<gtest_TypeParam_> {
    pub this_: *mut WordTyperTestWidenExponentialTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestWidenExponentialTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut WordTyperTestWidenExponentialTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut WordTyperTestWidenExponentialTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut WordTyperTestWidenExponentialTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut WordTyperTestWidenExponentialTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut WordTyperTestWidenExponentialTest<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut WordTyperTestWidenExponentialTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestDivideTest<gtest_TypeParam_> {
    pub base: FloatTyperTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub static GTEST_FLOAT_TYPER_TEST_DIVIDE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_float_typer_test_divide_registered() {
    *GTEST_FLOAT_TYPER_TEST_DIVIDE_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<Types<Float32Type, Float64Type>>::register_str::<
            FloatTyperTestDivideTest<Float32Type>,
            FloatTyperTestDivideTest<Float64Type>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 292);
                t_2.live()
            },
            c"FloatTyperTest".as_ptr(),
            c"Divide".as_ptr(),
            0,
            {
                generate_names::<Float32Type, Float64Type>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
impl<const N: usize> FloatTyperTestDivideTestTestBodyClosure_3<FloatType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, from: T, to: T, special_values: u32) -> FloatType<N>
    where
        FloatType<N>: Range<T>,
    {
        <FloatType<N> as Range<T>>::range(
            from,
            to,
            special_values,
            TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone),
        )
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FloatTyperTestDivideTestTestBodyClosure_2<FloatType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, elements: initializer_list<T>, special_values: u32) -> FloatType<N>
    where
        FloatType<N>: Set<T>,
    {
        <FloatType<N> as Set<T>>::set(
            elements,
            special_values,
            TestWithNativeContextAndZone::zone((*this).this_ as *mut TestWithNativeContextAndZone),
        )
    }
}

impl<const N: usize> FloatTyperTestDivideTestTestBodyClosure<FloatType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, value: T) -> FloatType<N>
    where
        FloatType<N>: ConstantF64<T>,
    {
        <FloatType<N> as ConstantF64<T>>::constant(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestDivideTestTestBodyClosure<gtest_TypeParam_> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestDivideTestTestBodyClosure_3<gtest_TypeParam_> {
    pub this_: *mut FloatTyperTestDivideTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestDivideTestTestBodyClosure_2<gtest_TypeParam_> {
    pub this_: *mut FloatTyperTestDivideTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestDivideTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut FloatTyperTestDivideTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut FloatTyperTestDivideTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut FloatTyperTestDivideTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut FloatTyperTestDivideTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut FloatTyperTestDivideTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut FloatTyperTestDivideTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

pub trait Range<T>: Sized {
    unsafe fn range(min: T, max: T, special_values: u32, zone: *mut Zone) -> Self;
}

pub trait Set<T>: Sized {
    unsafe fn set(elements: initializer_list<T>, special_values: u32, zone: *mut Zone) -> Self;
}

pub trait ConstantF64<T>: Sized {
    unsafe fn constant(constant: T) -> Self;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_> {
    pub base: FloatTyperTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
pub static GTEST_FLOAT_TYPER_TEST_SET_WITH_SPECIALS_AND_OVERFLOW_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_float_typer_test_set_with_specials_and_overflow_registered() {
    *GTEST_FLOAT_TYPER_TEST_SET_WITH_SPECIALS_AND_OVERFLOW_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<Types<Float32Type, Float64Type>>::register_str::<
            FloatTyperTestSetWithSpecialsAndOverflowTest<Float32Type>,
            FloatTyperTestSetWithSpecialsAndOverflowTest<Float64Type>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_s(
                    c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 342);
                t_2.live()
            },
            c"FloatTyperTest".as_ptr(),
            c"SetWithSpecialsAndOverflow".as_ptr(),
            0,
            {
                generate_names::<Float32Type, Float64Type>(t_3.p());
                t_3.live()
            },
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_2<gtest_TypeParam_> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure<gtest_TypeParam_> {
    pub this_: *mut FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_3<gtest_TypeParam_> {
    pub this_: *mut FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_>,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestSetWithSpecialsAndOverflowTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_>),
    pub setup: unsafe fn(
        *mut FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_>,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: std::marker::PhantomData<gtest_TypeParam_>,
}
