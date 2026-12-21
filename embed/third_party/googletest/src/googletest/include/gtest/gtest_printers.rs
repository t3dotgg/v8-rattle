// Copyright 2007, Google Inc.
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
// From third_party/googletest/src/googletest/include/gtest/gtest-printers.h
// What libv8.so has in another form than third_party/googletest/src/googletest/include/gtest/gtest_printers.rs, or alone.

use super::*;

/// The default case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormatForComparison<ToPrint, OtherOperand> {
    pub _empty: u8,
    pub _of: PhantomData<(ToPrint, OtherOperand)>,
}

pub type FormatForComparisonI8Array = FormatForComparison<array<i8, 4>, array<i8, 4>>;

pub type FormatForComparisonU8Array16 = FormatForComparison<array<u8, 16>, array<u8, 16>>;

pub type FormatForComparisonU8Array8 = FormatForComparison<array<u8, 8>, array<u8, 8>>;

pub type FormatForComparisonUsize = FormatForComparison<atomic<usize, __atomic_base<usize>>, u32>;

pub type FormatForComparisonPtrrtcvoidI32 = FormatForComparison<Ptr<rt::c_void>, unique_ptr<i32, default_delete<i32>>>;

pub type FormatForComparisonPtrrtcvoidIdleTask =
    FormatForComparison<Ptr<rt::c_void>, unique_ptr<IdleTask, default_delete<IdleTask>>>;

pub type FormatForComparisonU32Pair = FormatForComparison<pair<u32, u8>, pair<u32, u8>>;

pub type FormatForComparisonVariableAllocationInfo =
    FormatForComparison<pair<VariableAllocationInfo, i32>, pair<VariableAllocationInfo, i32>>;

pub type FormatForComparisonI32UniquePtr = FormatForComparison<unique_ptr<i32, default_delete<i32>>, Ptr<rt::c_void>>;

pub type FormatForComparisonIdleTask =
    FormatForComparison<unique_ptr<IdleTask, default_delete<IdleTask>>, Ptr<rt::c_void>>;

pub type FormatForComparisonString =
    FormatForComparison<vector<string, allocator<string>>, vector<string, allocator<string>>>;

pub type FormatForComparisonU8Vector = FormatForComparison<vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>;

pub type FormatForComparisonU32Vector = FormatForComparison<vector<u32, allocator<u32>>, vector<u32, allocator<u32>>>;

pub type FormatForComparisonU16 = FormatForComparison<vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

pub type FormatForComparisonU32 = FormatForComparison<u32, atomic<usize, __atomic_base<usize>>>;

pub type FormatForComparisonDependencyGroup = FormatForComparison<Flags<u32, u32, u32>, Flags<u32, u32, u32>>;

impl<T: Copy, OtherOperand: Copy> FormatForComparison<Ptr<T>, OtherOperand> {
    #[inline]
    pub unsafe fn format(ret: Ptr<string>, value: Ptr<Ptr<T>>) { print_to_string_ptr(ret, value); }
}

impl<ToPrint: Copy, OtherOperand: Copy> FormatForComparison<ToPrint, OtherOperand> {
    #[inline]
    pub unsafe fn format_5(ret: Ptr<string>, value: Ptr<ToPrint>)
    where
        ostream: Shl<ToPrint>,
    {
        print_to_string_2(ret, value);
    }

    #[inline]
    pub unsafe fn format_6<T: Copy, U: Copy>(ret: Ptr<string>, value: Ptr<ToPrint>)
    where
        Ptr<ToPrint>: PrintTo<T, U>,
    {
        print_to_string_5::<_, T, U>(ret, value);
    }

    #[inline]
    pub unsafe fn format_7<T: Copy>(ret: Ptr<string>, value: Ptr<ToPrint>)
    where
        Ptr<ostream>: string_format::OpShl<Ptr<ToPrint>, T>,
    {
        print_to_string_6::<_, T>(ret, value);
    }
}

impl<OtherOperand: Copy> FormatForComparison<u32, OtherOperand> {
    #[inline]
    pub unsafe fn format_8(ret: Ptr<string>, value: Ptr<u32>) { print_to_string_7(ret, value); }
}

impl<T: Copy, OtherOperand: Copy> FormatForComparison<Option<T>, OtherOperand> {
    #[inline]
    pub unsafe fn format(ret: Ptr<string>, value: Ptr<Option<T>>)
    where
        FunctionPointerPrinter: PrintValueWithValue<T>,
    {
        print_to_string_fn(ret, value);
    }
}

impl FormatForComparisonArray<[i32; 3], Ptr<i32>> {
    #[inline]
    pub unsafe fn format(ret: Ptr<string>, value: Ptr<i32>) {
        FormatForComparison::<Ptr<i32>, Ptr<i32>>::format(ret, value.p());
    }
}

/// Formats a comparison assertion (e.g. ASSERT_EQ, EXPECT_LT, and etc)
/// operand to be used in a failure message.  The type (but not value)
/// of the other operand may affect the format.  This allows us to
/// print a char* as a raw pointer when it is compared against another
/// char* or void*, and print it as a C string when it is compared
/// against an std::string object, for example.
///
/// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
pub unsafe fn format_for_comparison_failure_message_ptr<T2: Copy, T: Copy, U: Copy>(
    ret: Ptr<string>,
    value: Ptr<Ptr<T>>,
    p2: U,
) {
    FormatForComparison::<Ptr<T>, T2>::format(ret, value);
}

pub unsafe fn format_for_comparison_failure_message<T2: Copy, T: Copy, U: Copy, V: Copy>(
    ret: Ptr<string>,
    value: Ptr<T>,
    p2: Ptr<T2>,
) where
    U: Format<T, V>,
{
    <U as Format<T, V>>::format(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_2<T1: Copy, T2: Copy>(ret: Ptr<string>, value: Ptr<T1>, p2: Ptr<T2>)
where
    ostream: Shl<T1>,
{
    FormatForComparison::<T1, T2>::format_5(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_5<T1: Copy, T2: Copy, T: Copy, U: Copy>(
    ret: Ptr<string>,
    value: Ptr<T1>,
    p2: Ptr<T2>,
) where
    Ptr<T1>: PrintTo<T, U>,
{
    FormatForComparison::<T1, T2>::format_6::<T, U>(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_6<T1: Copy, T2: Copy, T: Copy>(
    ret: Ptr<string>,
    value: Ptr<T1>,
    p2: Ptr<T2>,
) where
    Ptr<ostream>: string_format::OpShl<Ptr<T1>, T>,
{
    FormatForComparison::<T1, T2>::format_7::<T>(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_7<T2: Copy>(ret: Ptr<string>, value: Ptr<u32>, p2: Ptr<T2>) {
    FormatForComparison::<u32, T2>::format_8(ret, value);
}

pub unsafe fn format_for_comparison_failure_message_fn<T: Copy>(
    ret: Ptr<string>,
    value: Ptr<Option<T>>,
    p2: Ptr<Option<T>>,
) where
    FunctionPointerPrinter: PrintValueWithValue<T>,
{
    FormatForComparison::<Option<T>, Option<T>>::format(ret, value);
}

pub unsafe fn print_to_pair<T1: Copy>(value: Ptr<pair<T1, i32>>, os: Ptr<ostream>)
where
    StreamPrinter: PrintValue<T1, T1>,
{
    print_i8(os, b'(' as i8);
    // We cannot use universal_print(value.first, os) here, as T1 may be
    // a reference type.  The same for printing value.second.
    UniversalPrinter::<T1>::print::<T1, StreamPrinter>(value.first, os);
    print_str(os, c", ".p());
    UniversalPrinter::print_2(value.second, os);
    print_i8(os, b')' as i8);
}

/// Implements printing a non-reference type T by letting the compiler
/// pick the right overload of PrintTo() for T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalPrinter<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

pub type UniversalPrinterI32Pair = UniversalPrinter<pair<i32, pair<i32, i32>>>;

impl<T: Copy> UniversalPrinter<Ptr<T>> {
    /// Note: we deliberately don't call this PrintTo(), as that name
    /// conflicts with ::testing::internal::PrintTo in the body of the
    /// function.
    #[inline]
    pub unsafe fn print_ptr(value: Ptr<T>, os: Ptr<ostream>) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_ptr(value, os);
    }
}

impl<T: Copy> UniversalPrinter<T> {
    #[inline]
    pub unsafe fn print<U: Copy, V: Copy>(value: U, os: Ptr<ostream>)
    where
        V: PrintValue<U, T>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to::<T, _, V>(value, os);
    }

    #[inline]
    pub unsafe fn print_5<U: Copy>(value: U, os: Ptr<ostream>)
    where
        U: PrintWithFallback<T>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_5::<T, _>(value, os);
    }

    #[inline]
    pub unsafe fn print_2(value: T, os: Ptr<ostream>)
    where
        ostream: Shl<T>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_3(value, os);
    }

    #[inline]
    pub unsafe fn print_4<U: Copy, V: Copy>(value: Ptr<T>, os: Ptr<ostream>)
    where
        Ptr<T>: PrintTo<U, V>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        <Ptr<T> as PrintTo<U, V>>::print_to(value, os);
    }

    #[inline]
    pub unsafe fn print_tuple<const N: usize>(value: Ptr<T>, os: Ptr<ostream>)
    where
        Ptr<T>: PrintTupleTo<N>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_tuple::<_, N>(value, os);
    }

    #[inline]
    pub unsafe fn print_6<U: Copy, V: Copy>(value: U, os: Ptr<ostream>)
    where
        Ptr<ostream>: string_format::OpShl<U, V>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_4::<_, V>(value, os);
    }
}

impl UniversalPrinter<Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn print_void(value: Ptr<rt::c_void>, os: Ptr<ostream>) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_void(value, os);
    }
}

impl UniversalPrinter<u32> {
    #[inline]
    pub unsafe fn print_7(value: u32, os: Ptr<ostream>) {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_6(value, os);
    }
}

impl<T: Copy> UniversalPrinter<Option<T>> {
    #[inline]
    pub unsafe fn print_fn(value: Option<T>, os: Ptr<ostream>)
    where
        FunctionPointerPrinter: PrintValueWithValue<T>,
    {
        // By default, ::testing::internal::PrintTo() is used for printing
        // the value.
        //
        // Thanks to Koenig look-up, if T is a class and has its own
        // PrintTo() function defined in its namespace, that function will
        // be visible here.  Since it is more specific than the generic ones
        // in ::testing::internal, it will be picked by the compiler in the
        // following statement - exactly what we want.
        print_to_fn::<T>(value, os);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniversalTersePrinter<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> UniversalTersePrinter<Ptr<T>> {
    #[inline]
    pub unsafe fn print_ptr(value: Ptr<T>, os: Ptr<ostream>) { universal_print_ptr(value, os); }
}

impl<T: Copy> UniversalTersePrinter<T> {
    #[inline]
    pub unsafe fn print_2(value: T, os: Ptr<ostream>)
    where
        ostream: Shl<T>,
    {
        universal_print_2(value, os);
    }

    #[inline]
    pub unsafe fn print_5<U: Copy, V: Copy>(value: Ptr<T>, os: Ptr<ostream>)
    where
        Ptr<T>: PrintTo<U, V>,
    {
        universal_print_4::<_, U, V>(value, os);
    }

    #[inline]
    pub unsafe fn print_3<U: Copy, V: Copy>(value: U, os: Ptr<ostream>)
    where
        Ptr<ostream>: string_format::OpShl<U, V>,
    {
        universal_print_5::<T, _, V>(value, os);
    }
}

impl UniversalTersePrinter<u32> {
    #[inline]
    pub unsafe fn print_6(value: u32, os: Ptr<ostream>) { universal_print_6(value, os); }
}

impl<T: Copy> UniversalTersePrinter<Option<T>> {
    #[inline]
    pub unsafe fn print_fn(value: Option<T>, os: Ptr<ostream>)
    where
        FunctionPointerPrinter: PrintValueWithValue<T>,
    {
        universal_print_fn::<T>(value, os);
    }
}

pub unsafe fn universal_print_2<T: Copy>(value: T, os: Ptr<ostream>)
where
    ostream: Shl<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<T>::print_2(value, os);
}

pub unsafe fn universal_print_4<T: Copy, U: Copy, V: Copy>(value: Ptr<T>, os: Ptr<ostream>)
where
    Ptr<T>: PrintTo<U, V>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<T>::print_4::<U, V>(value, os);
}

pub unsafe fn universal_print_5<T_2: Copy, T: Copy, U: Copy>(value: T, os: Ptr<ostream>)
where
    Ptr<ostream>: string_format::OpShl<T, U>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<T_2>::print_6::<_, U>(value, os);
}

pub unsafe fn universal_print_fn<T: Copy>(value: Option<T>, os: Ptr<ostream>)
where
    FunctionPointerPrinter: PrintValueWithValue<T>,
{
    // A workarond for the bug in VC++ 7.1 that prevents us from instantiating
    // UniversalPrinter with T directly.
    UniversalPrinter::<Option<T>>::print_fn(value, os);
}

pub unsafe fn print_to_string_2<T: Copy>(ret: Ptr<string>, value: Ptr<T>)
where
    ostream: Shl<T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<T>::print_2(*value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

pub unsafe fn print_to_string_5<T: Copy, U: Copy, V: Copy>(ret: Ptr<string>, value: Ptr<T>)
where
    Ptr<T>: PrintTo<U, V>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<T>::print_5::<U, V>(value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

pub unsafe fn print_to_string_6<T: Copy, U: Copy>(ret: Ptr<string>, value: Ptr<T>)
where
    Ptr<ostream>: string_format::OpShl<Ptr<T>, U>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<T>::print_3::<_, U>(value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}

pub unsafe fn print_to_string_fn<T: Copy>(ret: Ptr<string>, value: Ptr<Option<T>>)
where
    FunctionPointerPrinter: PrintValueWithValue<T>,
{
    rt::object!(ss = stringstream::construct());
    UniversalTersePrinter::<Option<T>>::print_fn(*value, ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
    ss.str(ret);
}
