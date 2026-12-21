// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, Construct_23, Construct_24, Construct_25, Construct_26, TypeParameterizedTest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::compiler::turboshaft::turboshaft_typer_unittest::{
    print_word32_type, print_word64_type,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::generate_names;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::Types;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::{CallWithValue, SortDispatch, __equal_to};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ostream::ostream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_vector::SmallVector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::string_format::OpShl;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::{type_parser, types};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::typer::{MakeRange, WordOperationTyper};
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
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
rt::derives!([T: Copy] WordTyperTest<T>, base: TestWithNativeContextAndZone);

#[cfg(feature = "unittests")]
impl<const N: usize> WordTyperTest<WordType<N>> {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTest<T> {
    pub base: TestWithNativeContextAndZone,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
rt::derives!([T: Copy] FloatTyperTest<T>, base: TestWithNativeContextAndZone);

#[cfg(feature = "unittests")]
impl<const N: usize> FloatTyperTest<FloatType<N>> {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContextAndZone::destroy(self); }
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
    pub _of: PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Slices<T> {
    pub slices: vector<T, allocator<T>>,
}

impl<T: Copy> Slices<T> {
    #[inline]
    pub unsafe fn destroy(&self) { self.slices.destroy(); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(slices: initializer_list<T>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { slices: vector::from_initializer_list(slices) }
    }
}

impl<T: Copy> rt::Destroy for Slices<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Slices<T>) { Slices::<T>::destroy(&*this) }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<ostream> as OpShl<Ptr<Slices<Word32Type>>, Word32Type>: op_shl(os: Self, slices: Ptr<Slices<Word32Type>>) -> Self = print_word32_type);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<ostream> as OpShl<Ptr<Slices<Word64Type>>, Word64Type>: op_shl(os: Self, slices: Ptr<Slices<Word64Type>>) -> Self = print_word64_type);

/// We define operator<= here for Type so that we can use gtest's EXPECT_LE to
/// check for subtyping and have the default printing.
#[inline]
pub unsafe fn le(lhs: Ptr<Type>, rhs: Ptr<Type>) -> bool { lhs.is_subtype_of(rhs) }

pub trait IsSubtypeOf: Sized {
    unsafe fn is_subtype_of(&self, other: Ptr<Self>) -> bool;
}

#[inline]
pub unsafe fn le_slices<const N: usize>(lhs: Ptr<Slices<WordType<N>>>, rhs: Ptr<WordType<N>>) -> bool
where
    WordType<N>: IsSubtypeOf,
{
    for s in rt::each(lhs.slices.begin().__i, lhs.slices.end().__i) {
        if !<WordType<N> as IsSubtypeOf>::is_subtype_of(&s, rhs) {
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
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
rt::derives!([gtest_TypeParam_: Copy] WordTyperTestAddTest<gtest_TypeParam_>, base: WordTyperTest<gtest_TypeParam_>);

#[cfg(feature = "unittests")]
impl<const N: usize> WordTyperTestAddTest<WordType<N>> {
    #[inline]
    pub unsafe fn destroy(&self) { WordTyperTest::<WordType<N>>::destroy(self); }
}

#[cfg(feature = "unittests")]
pub static GTEST_WORD_TYPER_TEST_ADD_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_word_typer_test_add_registered() {
    *GTEST_WORD_TYPER_TEST_ADD_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 76));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Word32Type, Word64Type>());
        TypeParameterizedTest::<Types<Word32Type, Word64Type>>::register_str::<
            WordTyperTestAddTest<Word32Type>,
            WordTyperTestAddTest<Word64Type>,
        >(a, t_2.p(), c"WordTyperTest".p(), c"Add".p(), 0, t_3)
    };
}

#[cfg(feature = "unittests")]
rt::forward!(WordTyperTestAddTest<Word32Type> as Construct_25: construct(&self) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(WordTyperTestAddTest<Word64Type> as Construct_25: construct(&self) = Self::construct);

#[cfg(feature = "unittests")]
impl<const N: usize> WordTyperTestAddTestTestBodyClosure_2<WordType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(&self, elements: initializer_list<T>) -> WordType<N>
    where
        SmallVector<T, 16>: rt::Destroy,
        Ptr<T>: SortDispatch,
        __equal_to: CallWithValue<T, T, T, T>,
        WordType<N>: types::Set<T> + type_parser::Range<T>,
        WordOperationTyper<N>: MakeRange<T>,
    {
        rt::object!(SmallVector<T, 16>, t = <SmallVector<T, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(elements, rt::zeroed::<allocator<T>>()));
        WordOperationTyper::<N>::from_elements::<T>(t, self.this_.zone())
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> WordTyperTestAddTestTestBodyClosure_3<WordType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(&self, from: T, to: T) -> WordType<N>
    where
        WordType<N>: type_parser::Range<T>,
    {
        <WordType<N> as type_parser::Range<T>>::range(from, to, self.this_.zone())
    }
}

impl<const N: usize> WordTyperTestAddTestTestBodyClosure<WordType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(&self, value: T) -> WordType<N>
    where
        WordType<N>: Constant<T>,
    {
        <WordType<N> as Constant<T>>::constant(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestAddTestTestBodyClosure<gtest_TypeParam_> {
    pub _empty: u8,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestAddTestTestBodyClosure_2<gtest_TypeParam_> {
    pub this_: Ptr<WordTyperTestAddTest<gtest_TypeParam_>>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestAddTestTestBodyClosure_3<gtest_TypeParam_> {
    pub this_: Ptr<WordTyperTestAddTest<gtest_TypeParam_>>,
    pub _of: PhantomData<gtest_TypeParam_>,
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
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub trait Constant<T>: Sized {
    unsafe fn constant(constant: T) -> Self;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestWidenExponentialTest<gtest_TypeParam_> {
    pub base: WordTyperTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
rt::derives!([gtest_TypeParam_: Copy] WordTyperTestWidenExponentialTest<gtest_TypeParam_>, base: WordTyperTest<gtest_TypeParam_>);

#[cfg(feature = "unittests")]
impl<const N: usize> WordTyperTestWidenExponentialTest<WordType<N>> {
    #[inline]
    pub unsafe fn destroy(&self) { WordTyperTest::<WordType<N>>::destroy(self); }
}

#[cfg(feature = "unittests")]
pub static GTEST_WORD_TYPER_TEST_WIDEN_EXPONENTIAL_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_word_typer_test_widen_exponential_registered() {
    *GTEST_WORD_TYPER_TEST_WIDEN_EXPONENTIAL_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 192));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Word32Type, Word64Type>());
        TypeParameterizedTest::<Types<Word32Type, Word64Type>>::register_str::<
            WordTyperTestWidenExponentialTest<Word32Type>,
            WordTyperTestWidenExponentialTest<Word64Type>,
        >(a, t_2.p(), c"WordTyperTest".p(), c"WidenExponential".p(), 0, t_3)
    };
}

#[cfg(feature = "unittests")]
rt::forward!(WordTyperTestWidenExponentialTest<Word32Type> as Construct_26: construct(&self) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(WordTyperTestWidenExponentialTest<Word64Type> as Construct_26: construct(&self) = Self::construct);

#[cfg(feature = "unittests")]
impl<const N: usize> WordTyperTestWidenExponentialTestTestBodyClosure_3<WordType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(&self, elements: initializer_list<T>) -> WordType<N>
    where
        SmallVector<T, 16>: rt::Destroy,
        Ptr<T>: SortDispatch,
        __equal_to: CallWithValue<T, T, T, T>,
        WordType<N>: types::Set<T> + type_parser::Range<T>,
        WordOperationTyper<N>: MakeRange<T>,
    {
        rt::object!(SmallVector<T, 16>, t = <SmallVector<T, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(elements, rt::zeroed::<allocator<T>>()));
        WordOperationTyper::<N>::from_elements::<T>(t, self.this_.zone())
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> WordTyperTestWidenExponentialTestTestBodyClosure_2<WordType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(&self, from: T, to: T) -> WordType<N>
    where
        WordType<N>: type_parser::Range<T>,
    {
        <WordType<N> as type_parser::Range<T>>::range(from, to, self.this_.zone())
    }
}

impl<const N: usize> WordTyperTestWidenExponentialTestTestBodyClosure<WordType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(&self, value: T) -> WordType<N>
    where
        WordType<N>: Constant<T>,
    {
        <WordType<N> as Constant<T>>::constant(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestWidenExponentialTestTestBodyClosure<gtest_TypeParam_> {
    pub _empty: u8,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestWidenExponentialTestTestBodyClosure_3<gtest_TypeParam_> {
    pub this_: Ptr<WordTyperTestWidenExponentialTest<gtest_TypeParam_>>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WordTyperTestWidenExponentialTestTestBodyClosure_2<gtest_TypeParam_> {
    pub this_: Ptr<WordTyperTestWidenExponentialTest<gtest_TypeParam_>>,
    pub _of: PhantomData<gtest_TypeParam_>,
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
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
macro_rules! expect_wexp {
    ($this:expr, $old_type:expr, $new_type:expr, $doubled_in_size:expr, $n:literal) => {
        {
            let ot = $old_type;
            let nt = $new_type;
            let result = crate::src::compiler::turboshaft::typer::WordOperationTyper::<32>::widen_exponential(ot.p(), nt, $this.zone());
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le::<32>(c"ot".p(), c"result".p(), ot.p(), result.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
            }
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le::<32>(c"nt".p(), c"result".p(), nt.p(), result.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
            }
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($doubled_in_size(ot.p(), result.p())), expected_result: true });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc");
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"DoubledInSize(ot, result)".p(), c"false".p(), c"true".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_wexp;

#[cfg(feature = "unittests")]
macro_rules! expect_wexp_2 {
    ($this:expr, $old_type:expr, $new_type:expr, $doubled_in_size:expr, $n:literal) => {
        {
            let ot = $old_type;
            let nt = $new_type;
            let result = crate::src::compiler::turboshaft::typer::WordOperationTyper::<64>::widen_exponential(ot.p(), nt, $this.zone());
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le::<64>(c"ot".p(), c"result".p(), ot.p(), result.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
            }
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le::<64>(c"nt".p(), c"result".p(), nt.p(), result.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
            }
            rt::scoped!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation, gtest_are_ = crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResultExpectation { assertion_result: crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::from_bool($doubled_in_size(ot.p(), result.p())), expected_result: true });
            if !gtest_are_.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                let a = crate::lib::string_view::string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc");
                rt::object!(crate::lib::string::string, t_2 = crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"DoubledInSize(ot, result)".p(), c"false".p(), c"true".p()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct_string_view(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, a, $n, t_2.to_basic_string_view()));
                t_3.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_wexp_2;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestDivideTest<gtest_TypeParam_> {
    pub base: FloatTyperTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
rt::derives!([gtest_TypeParam_: Copy] FloatTyperTestDivideTest<gtest_TypeParam_>, base: FloatTyperTest<gtest_TypeParam_>);

#[cfg(feature = "unittests")]
impl<const N: usize> FloatTyperTestDivideTest<FloatType<N>> {
    #[inline]
    pub unsafe fn destroy(&self) { FloatTyperTest::<FloatType<N>>::destroy(self); }
}

#[cfg(feature = "unittests")]
pub static GTEST_FLOAT_TYPER_TEST_DIVIDE_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_float_typer_test_divide_registered() {
    *GTEST_FLOAT_TYPER_TEST_DIVIDE_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 292));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Float32Type, Float64Type>());
        TypeParameterizedTest::<Types<Float32Type, Float64Type>>::register_str::<
            FloatTyperTestDivideTest<Float32Type>,
            FloatTyperTestDivideTest<Float64Type>,
        >(a, t_2.p(), c"FloatTyperTest".p(), c"Divide".p(), 0, t_3)
    };
}

#[cfg(feature = "unittests")]
rt::forward!(FloatTyperTestDivideTest<Float32Type> as Construct_23: construct(&self) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(FloatTyperTestDivideTest<Float64Type> as Construct_23: construct(&self) = Self::construct);

#[cfg(feature = "unittests")]
impl<const N: usize> FloatTyperTestDivideTestTestBodyClosure_2<FloatType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(&self, elements: initializer_list<T>, special_values: u32) -> FloatType<N>
    where
        FloatType<N>: Set<T>,
    {
        <FloatType<N> as Set<T>>::set(elements, special_values, self.this_.zone())
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> FloatTyperTestDivideTestTestBodyClosure_3<FloatType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(&self, from: T, to: T, special_values: u32) -> FloatType<N>
    where
        FloatType<N>: Range<T>,
    {
        <FloatType<N> as Range<T>>::range(from, to, special_values, self.this_.zone())
    }
}

impl<const N: usize> FloatTyperTestDivideTestTestBodyClosure<FloatType<N>> {
    #[inline]
    pub unsafe fn call<T: Copy>(&self, value: T) -> FloatType<N>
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
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestDivideTestTestBodyClosure_3<gtest_TypeParam_> {
    pub this_: Ptr<FloatTyperTestDivideTest<gtest_TypeParam_>>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestDivideTestTestBodyClosure_2<gtest_TypeParam_> {
    pub this_: Ptr<FloatTyperTestDivideTest<gtest_TypeParam_>>,
    pub _of: PhantomData<gtest_TypeParam_>,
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
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub trait Range<T>: Sized {
    unsafe fn range(min: T, max: T, special_values: u32, zone: Ptr<Zone>) -> Self;
}

pub trait Set<T>: Sized {
    unsafe fn set(elements: initializer_list<T>, special_values: u32, zone: Ptr<Zone>) -> Self;
}

pub trait ConstantF64<T>: Sized {
    unsafe fn constant(constant: T) -> Self;
}

#[cfg(feature = "unittests")]
macro_rules! expect_div {
    ($this:expr, $lhs:expr, $rhs:expr, $result:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_float_type::<32>($text.p(), $text_2.p(), $result, Ptr::to(&mut crate::src::compiler::turboshaft::typer::FloatOperationTyper::<32>::divide($lhs, $rhs, $this.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_div;

#[cfg(feature = "unittests")]
macro_rules! expect_div_2 {
    ($this:expr, $lhs:expr, $rhs:expr, $result:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_float_type::<64>($text.p(), $text_2.p(), $result, Ptr::to(&mut crate::src::compiler::turboshaft::typer::FloatOperationTyper::<64>::divide($lhs, $rhs, $this.zone()))));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_div_2;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_> {
    pub base: FloatTyperTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
rt::derives!([gtest_TypeParam_: Copy] FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_>, base: FloatTyperTest<gtest_TypeParam_>);

#[cfg(feature = "unittests")]
impl<const N: usize> FloatTyperTestSetWithSpecialsAndOverflowTest<FloatType<N>> {
    #[inline]
    pub unsafe fn destroy(&self) { FloatTyperTest::<FloatType<N>>::destroy(self); }
}

#[cfg(feature = "unittests")]
pub static GTEST_FLOAT_TYPER_TEST_SET_WITH_SPECIALS_AND_OVERFLOW_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_float_typer_test_set_with_specials_and_overflow_registered() {
    *GTEST_FLOAT_TYPER_TEST_SET_WITH_SPECIALS_AND_OVERFLOW_REGISTERED.p().m() = {
        let a = Ptr::new(rt::EMPTY.as_ptr());
        rt::scoped!(
            string,
            t = string::with_value(
                c"../../test/unittests/compiler/turboshaft/turboshaft-typer-unittest.cc".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(CodeLocation, t_2 = CodeLocation::new(t.p(), 342));
        rt::object!(vector<string, allocator<string>>, t_3 = generate_names::<Float32Type, Float64Type>());
        TypeParameterizedTest::<Types<Float32Type, Float64Type>>::register_str::<
            FloatTyperTestSetWithSpecialsAndOverflowTest<Float32Type>,
            FloatTyperTestSetWithSpecialsAndOverflowTest<Float64Type>,
        >(a, t_2.p(), c"FloatTyperTest".p(), c"SetWithSpecialsAndOverflow".p(), 0, t_3)
    };
}

#[cfg(feature = "unittests")]
rt::forward!(FloatTyperTestSetWithSpecialsAndOverflowTest<Float32Type> as Construct_24: construct(&self) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(FloatTyperTestSetWithSpecialsAndOverflowTest<Float64Type> as Construct_24: construct(&self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_2<gtest_TypeParam_> {
    pub _empty: u8,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure<gtest_TypeParam_> {
    pub this_: Ptr<FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_>>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatTyperTestSetWithSpecialsAndOverflowTestTestBodyClosure_3<gtest_TypeParam_> {
    pub this_: Ptr<FloatTyperTestSetWithSpecialsAndOverflowTest<gtest_TypeParam_>>,
    pub _of: PhantomData<gtest_TypeParam_>,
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
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/test/unittests/compiler/turboshaft/turboshaft_typer_unittest.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
