// Copyright 2008, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/gtest-param-test.h

use crate::lib::bit_reference::__bit_iterator;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    NewWithCardinalityInterface, __shared_ptr_pointer, allocator, default_delete, shared_ptr_shared_ptr_default_delete,
    unique_ptr,
};
use crate::lib::tuple::tuple;
use crate::lib::vector::vector;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::wasm::value_type::{IndependentHeapType, IndependentValueType};
use crate::test_::unittests::copies::lib::tuple::TupleIndependentValueTypeSharedFlag;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::FlatTupleIndependentValueType;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::RangeGenerator;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    FlatTuple, FlatTuple11, FlatTuple3, FlatTuple4, FlatTuple9,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolder, NewWithValueAndValue, ParamGenerator, ParamGeneratorInterface, ValueArray, ValuesIn,
    ValuesInIteratorRangeGenerator,
};
use rt::{Place as _, Ptr, Text as _};

// Functions producing parameter generators.
//
// Google Test uses these generators to produce parameters for value-
// parameterized tests. When a parameterized test suite is instantiated
// with a particular generator, Google Test creates and runs tests
// for each element in the sequence produced by the generator.
//
// In the following sample, tests from test suite FooTest are instantiated
// each three times with parameter values 3, 5, and 8:
//
// class FooTest : public TestWithParam<int> { ... };
//
// TEST_P(FooTest, TestThis) {
// }
// TEST_P(FooTest, TestThat) {
// }
// INSTANTIATE_TEST_SUITE_P(TestSequence, FooTest, Values(3, 5, 8));

/// Range() returns generators providing sequences of values in a range.
///
/// Synopsis:
/// Range(start, end)
///   - returns a generator producing a sequence of values {start, start+1,
///     start+2, ..., }.
/// Range(start, end, step)
///   - returns a generator producing a sequence of values {start, start+step,
///     start+step+step, ..., }.
/// Notes:
///   * The generated sequences never include end. For example, Range(1, 5)
///     returns a generator producing a sequence {1, 2, 3, 4}. Range(1, 9, 2)
///     returns a generator producing {1, 3, 5, 7}.
///   * start and end must have the same type. That type may be any integral or
///     floating-point type or a user defined type satisfying these conditions:
///     * It must be assignable (have operator=() defined).
///     * It must have operator+() (operator+(int-compatible type) for
///       two-operand version).
///     * It must have operator<() defined.
///     Elements in the resulting sequences will also have that type.
///   * Condition start < end must be satisfied in order for resulting sequences
///     to contain any elements.
pub unsafe fn range_with_step(ret: Ptr<ParamGenerator<i32>>, start: i32, end: i32, step: i32) {
    *ret.m() = ParamGenerator::new(
        rt::new_at(
            rt::operator_new(size_of::<RangeGenerator>()).cast::<RangeGenerator>(),
            RangeGenerator::new(start, end, step),
        )
        .cast(),
    );
}

pub unsafe fn range(ret: Ptr<ParamGenerator<i32>>, start: i32, end: i32) { range_with_step(ret, start, end, 1); }

/// ValuesIn() function allows generation of tests with parameters coming from
/// a container.
///
/// Synopsis:
/// ValuesIn(const T (&array)[N])
///   - returns a generator producing sequences with elements from
///     a C-style array.
/// ValuesIn(const Container& container)
///   - returns a generator producing sequences with elements from
///     an STL-style container.
/// ValuesIn(Iterator begin, Iterator end)
///   - returns a generator producing sequences with elements from
///     a range [begin, end) defined by a pair of STL-style iterators. These
///     iterators can also be plain C pointers.
///
/// Please note that ValuesIn copies the values from the containers
/// passed in and keeps them to generate tests in RUN_ALL_TESTS().
///
/// Examples:
///
/// This instantiates tests from test suite StringTest
/// each with C-string values of "foo", "bar", and "baz":
///
/// const char* strings[] = {"foo", "bar", "baz"};
/// INSTANTIATE_TEST_SUITE_P(StringSequence, StringTest, ValuesIn(strings));
///
/// This instantiates tests from test suite StlStringTest
/// each with STL strings with values "a" and "b":
///
/// ::std::vector< ::std::string> GetParameterStrings() {
///   ::std::vector< ::std::string> v;
///   v.push_back("a");
///   v.push_back("b");
///   return v;
/// }
///
/// INSTANTIATE_TEST_SUITE_P(CharSequence,
///                          StlStringTest,
///                          ValuesIn(GetParameterStrings()));
///
///
/// This will also instantiate tests from CharTest
/// each with parameter values 'a' and 'b':
///
/// ::std::list<char> GetParameterChars() {
///   ::std::list<char> list;
///   list.push_back('a');
///   list.push_back('b');
///   return list;
/// }
/// ::std::list<char> l = GetParameterChars();
/// INSTANTIATE_TEST_SUITE_P(CharSequence2,
///                          CharTest,
///                          ValuesIn(l.begin(), l.end()));
pub unsafe fn values_in_begin<ForwardIterator: Copy, T: Copy>(
    ret: Ptr<ParamGenerator<T>>,
    begin: ForwardIterator,
    end: ForwardIterator,
) where
    unique_ptr<ParamGeneratorInterface<T>, default_delete<ParamGeneratorInterface<T>>>: rt::Destroy,
    __shared_ptr_pointer<
        Ptr<ParamGeneratorInterface<T>>,
        shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        allocator<ParamGeneratorInterface<T>>,
    >: NewWithCardinalityInterface<
            ParamGeneratorInterface<T>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        >,
    ValuesInIteratorRangeGenerator<T>: New<ForwardIterator>,
{
    *ret.m() = ParamGenerator::<T>::new(
        rt::new_at(
            rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<T>>())
                .cast::<ValuesInIteratorRangeGenerator<T>>(),
            <ValuesInIteratorRangeGenerator<T> as New<ForwardIterator>>::new(begin, end),
        )
        .cast(),
    );
}

pub unsafe fn values_in_begin_bool(
    ret: Ptr<ParamGenerator<bool>>,
    begin: __bit_iterator<VectorBool, true>,
    end: __bit_iterator<VectorBool, true>,
) {
    let p = rt::operator_new(size_of::<ValuesInIteratorRangeGenerator<bool, VectorBool>>())
        .cast::<ValuesInIteratorRangeGenerator<bool, VectorBool>>();
    p.construct(begin, end);
    *ret.m() = ParamGenerator::new(p.cast());
}

pub trait New<ForwardIterator>: Sized {
    unsafe fn new(begin: ForwardIterator, end: ForwardIterator) -> Self;
}

pub unsafe fn values_in<T: Copy, const N: usize>(ret: Ptr<ParamGenerator<T>>, array: Ptr<[T; N]>)
where
    unique_ptr<ParamGeneratorInterface<T>, default_delete<ParamGeneratorInterface<T>>>: rt::Destroy,
    __shared_ptr_pointer<
        Ptr<ParamGeneratorInterface<T>>,
        shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        allocator<ParamGeneratorInterface<T>>,
    >: NewWithCardinalityInterface<
            ParamGeneratorInterface<T>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        >,
    ValuesInIteratorRangeGenerator<T>: New<Ptr<T>>,
{
    values_in_begin::<Ptr<T>, _>(ret, array.cast(), array.cast::<T>().add(N));
}

/// Forward declarations of ValuesIn(), which is implemented in
/// include/gtest/gtest-param-test.h.
pub unsafe fn values_in_vector_bool(ret: Ptr<ParamGenerator<bool>>, container: Ptr<VectorBool>) {
    values_in_begin_bool(ret, container.begin(), container.end());
}

pub unsafe fn values_in_vector<T: Copy>(ret: Ptr<ParamGenerator<T>>, container: Ptr<vector<T, allocator<T>>>)
where
    unique_ptr<ParamGeneratorInterface<T>, default_delete<ParamGeneratorInterface<T>>>: rt::Destroy,
    __shared_ptr_pointer<
        Ptr<ParamGeneratorInterface<T>>,
        shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        allocator<ParamGeneratorInterface<T>>,
    >: NewWithCardinalityInterface<
            ParamGeneratorInterface<T>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        >,
    ValuesInIteratorRangeGenerator<T>: New<__wrap_iter<Ptr<T>>>,
{
    values_in_begin(ret, container.begin(), container.end());
}

rt::forward!(Ptr<ParamGenerator<bool>> as ValuesIn<VectorBool>: values_in(ret: Self, container: Ptr<VectorBool>) = values_in_vector_bool);

impl<T: Copy> ValuesIn<vector<T, allocator<T>>> for Ptr<ParamGenerator<T>>
where
    unique_ptr<ParamGeneratorInterface<T>, default_delete<ParamGeneratorInterface<T>>>: rt::Destroy,
    __shared_ptr_pointer<
        Ptr<ParamGeneratorInterface<T>>,
        shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        allocator<ParamGeneratorInterface<T>>,
    >: NewWithCardinalityInterface<
            ParamGeneratorInterface<T>,
            shared_ptr_shared_ptr_default_delete<ParamGeneratorInterface<T>, ParamGeneratorInterface<T>>,
        >,
    ValuesInIteratorRangeGenerator<T>: New<__wrap_iter<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn values_in(ret: Self, container: Ptr<vector<T, allocator<T>>>) { values_in_vector::<T>(ret, container) }
}

/// Values() allows generating tests from explicitly specified list of
/// parameters.
///
/// Synopsis:
/// Values(T v1, T v2, ..., T vN)
///   - returns a generator producing sequences with elements v1, v2, ..., vN.
///
/// For example, this instantiates tests from test suite BarTest each
/// with values "one", "two", and "three":
///
/// INSTANTIATE_TEST_SUITE_P(NumSequence,
///                          BarTest,
///                          Values("one", "two", "three"));
///
/// This instantiates tests from test suite BazTest each with values 1, 2, 3.5.
/// The exact type of values will depend on the type of parameter in BazTest.
///
/// INSTANTIATE_TEST_SUITE_P(FloatingNumbers, BazTest, Values(1, 2, 3.5));
pub unsafe fn values_with_2_args<T0: Copy>(v: T0, v_2: T0) -> ValueArray<FlatTuple<T0>> {
    ValueArray::<FlatTuple<T0>>::new(v, v_2)
}

pub unsafe fn values_with_9_args<T0: Copy, T5: Copy>(
    v: T0,
    v_2: T0,
    v_3: T0,
    v_4: T0,
    v_5: T0,
    v_6: T5,
    v_7: T5,
    v_8: T5,
    v_9: T5,
) -> ValueArray<FlatTuple9<T0, T5>> {
    ValueArray::<FlatTuple9<T0, T5>>::new(v, v_2, v_3, v_4, v_5, v_6, v_7, v_8, v_9)
}

pub unsafe fn values_with_3_args<T0: Copy>(v: T0, v_2: T0, v_3: T0) -> ValueArray<FlatTuple3<T0>> {
    ValueArray::<FlatTuple3<T0>>::new(v, v_2, v_3)
}

pub unsafe fn values_with_4_args<T0: Copy>(v: T0, v_2: T0, v_3: T0, v_4: T0) -> ValueArray<FlatTuple4<T0>>
where
    ValueArray<FlatTuple4<T0>>: NewWithValue<T0>,
{
    <ValueArray<FlatTuple4<T0>> as NewWithValue<T0>>::new(v, v_2, v_3, v_4)
}

pub unsafe fn values_with_11_args<T0: Copy, T5: Copy>(
    v: T0,
    v_2: T0,
    v_3: T0,
    v_4: T0,
    v_5: T0,
    v_6: T5,
    v_7: T5,
    v_8: T5,
    v_9: T5,
    v_10: T5,
    v_11: T5,
) -> ValueArray<FlatTuple11<T0, T5>> {
    ValueArray::<FlatTuple11<T0, T5>>::new(v, v_2, v_3, v_4, v_5, v_6, v_7, v_8, v_9, v_10, v_11)
}

pub unsafe fn values(
    v: IndependentValueType,
    v_2: IndependentValueType,
    v_3: IndependentValueType,
    v_4: IndependentValueType,
    v_5: IndependentValueType,
    v_6: IndependentHeapType,
    v_7: IndependentHeapType,
    v_8: IndependentHeapType,
    v_9: IndependentHeapType,
    v_10: IndependentHeapType,
    v_11: IndependentHeapType,
    v_12: IndependentHeapType,
) -> ValueArray<FlatTupleIndependentValueType> {
    ValueArray::<FlatTupleIndependentValueType>::new(v, v_2, v_3, v_4, v_5, v_6, v_7, v_8, v_9, v_10, v_11, v_12)
}

pub trait NewWithValue<Ts0>: Sized {
    unsafe fn new(v: Ts0, v_2: Ts0, v_3: Ts0, v_4: Ts0) -> Self;
}

/// bool() allows generating tests with parameters in a set of (false, true).
///
/// Synopsis:
/// bool()
///   - returns a generator producing sequences with elements {false, true}.
///
/// It is useful when testing code that depends on Boolean flags. Combinations
/// of multiple flags can be tested when several bool()'s are combined using
/// Combine() function.
///
/// In the following example all tests in the test suite FlagDependentTest
/// will be instantiated twice with parameters false and true.
///
/// class FlagDependentTest : public testing::TestWithParam<bool> {
///   virtual void set_up() {
///     external_flag = GetParam();
///   }
/// }
/// INSTANTIATE_TEST_SUITE_P(BoolSequence, FlagDependentTest, bool());
#[inline]
pub unsafe fn bool_(ret: Ptr<ParamGenerator<bool>>) {
    values_with_2_args(false, true).to_param_generator::<_, VectorBool>(ret);
}

/// Combine() allows the user to combine two or more sequences to produce
/// values of a Cartesian product of those sequences' elements.
///
/// Synopsis:
/// Combine(gen1, gen2, ..., genN)
///   - returns a generator producing sequences with elements coming from
///     the Cartesian product of elements from the sequences generated by
///     gen1, gen2, ..., genN. The sequence elements will have a type of
///     std::tuple<T1, T2, ..., TN> where T1, T2, ..., TN are the types
///     of elements from sequences produces by gen1, gen2, ..., genN.
///
/// Example:
///
/// This will instantiate tests in test suite AnimalTest each one with
/// the parameter values tuple("cat", BLACK), tuple("cat", WHITE),
/// tuple("dog", BLACK), and tuple("dog", WHITE):
///
/// enum Color { BLACK, GRAY, WHITE };
/// class AnimalTest
///     : public testing::TestWithParam<std::tuple<const char*, Color> > {...};
///
/// TEST_P(AnimalTest, AnimalLooksNice) {...}
///
/// INSTANTIATE_TEST_SUITE_P(AnimalVariations, AnimalTest,
///                          Combine(Values("cat", "dog"),
///                                  Values(BLACK, WHITE)));
///
/// This will instantiate tests in FlagDependentTest with all variations of two
/// Boolean flags:
///
/// class FlagDependentTest
///     : public testing::TestWithParam<std::tuple<bool, bool> > {
///   virtual void set_up() {
///     // Assigns external_flag_1 and external_flag_2 values from the tuple.
///     std::tie(external_flag_1, external_flag_2) = GetParam();
///   }
/// };
///
/// TEST_P(FlagDependentTest, TestFeature1) {
///   // Test your code using external_flag_1 and external_flag_2 here.
/// }
/// INSTANTIATE_TEST_SUITE_P(TwoBoolSequence, FlagDependentTest,
///                          Combine(bool(), bool()));
pub unsafe fn combine<Generator1: Copy, T: Copy, U: Copy>(
    ret: Ptr<CartesianProductHolder<T>>,
    g: U,
    g_2: Ptr<Generator1>,
) where
    T: NewWithValueAndValue<U, Ptr<Generator1>>,
{
    *ret.m() = CartesianProductHolder::<T>::new::<U, Ptr<Generator1>>(g, g_2);
}

pub unsafe fn combine_bool<T: Copy>(
    g: Ptr<ValueArray<T>>,
    g_2: ValueArray<FlatTuple<bool>>,
    g_3: ValueArray<FlatTuple<bool>>,
) -> CartesianProductHolder<tuple<ValueArray<T>, ValueArray<FlatTuple<bool>>, ValueArray<FlatTuple<bool>>>> {
    CartesianProductHolder::new_independent_value_type(g, g_2, g_3)
}

pub unsafe fn combine_shared_flag(
    g: Ptr<ValueArray<FlatTuple11<IndependentValueType, IndependentHeapType>>>,
    g_2: ValueArray<FlatTuple<SharedFlag>>,
) -> CartesianProductHolder<TupleIndependentValueTypeSharedFlag> {
    CartesianProductHolder::new(g, g_2)
}
