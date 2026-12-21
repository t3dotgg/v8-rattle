// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/source_location

use crate::lib::source_location::source_location_impl;
use rt::{Place as _, Ptr, Text as _};

pub static SOURCE_LOCATION_IMPL_69_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/cctest.cc".as_ptr()), _m_function_name: Ptr::new(c"virtual void TestPlatform::PostDelayedTaskOnWorkerThreadImpl(v8::TaskPriority, std::unique_ptr<v8::Task>, double, const v8::SourceLocation &)".as_ptr()), _m_line: 453, _m_column: 31 });

pub static SOURCE_LOCATION_IMPL_134_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/cctest.cc".as_ptr()), _m_function_name: Ptr::new(c"virtual void TestPlatform::PostTaskOnWorkerThreadImpl(v8::TaskPriority, std::unique_ptr<v8::Task>, const v8::SourceLocation &)".as_ptr()), _m_line: 447, _m_column: 31 });

pub static SOURCE_LOCATION_IMPL_14_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/heap/heap-utils.cc".as_ptr()), _m_function_name: Ptr::new(c"virtual void v8::internal::heap::MockTaskRunner::PostDelayedTaskImpl(std::unique_ptr<Task>, double, const SourceLocation &)".as_ptr()), _m_line: 370, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_30_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/heap/heap-utils.cc".as_ptr()), _m_function_name: Ptr::new(c"virtual void v8::internal::heap::MockTaskRunner::PostNonNestableTaskImpl(std::unique_ptr<Task>, const SourceLocation &)".as_ptr()), _m_line: 364, _m_column: 5 });

pub static SOURCE_LOCATION_IMPL_44_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/heap/heap-utils.h".as_ptr()),
    _m_function_name: Ptr::new(c"virtual v8::internal::heap::MockPlatform::~MockPlatform()".as_ptr()),
    _m_line: 75,
    _m_column: 35,
});

pub static SOURCE_LOCATION_IMPL_78_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-accessor-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::(anonymous namespace)::TestStubCacheOffsetCalculation(StubCache::Table)".as_ptr(),
    ),
    _m_line: 33,
    _m_column: 19,
});

pub static SOURCE_LOCATION_IMPL_160_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-accessor-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::(anonymous namespace)::TestStubCacheOffsetCalculation(StubCache::Table)".as_ptr(),
    ),
    _m_line: 34,
    _m_column: 18,
});

pub static SOURCE_LOCATION_IMPL_117_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-accessor-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::TestTryProbeStubCache()".as_ptr()),
    _m_line: 151,
    _m_column: 23,
});

pub static SOURCE_LOCATION_IMPL_41_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-accessor-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::TestTryProbeStubCache()".as_ptr()),
    _m_line: 152,
    _m_column: 19,
});

pub static SOURCE_LOCATION_IMPL_147_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-accessor-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::TestTryProbeStubCache()".as_ptr()),
    _m_line: 164,
    _m_column: 16,
});

pub static SOURCE_LOCATION_IMPL_139_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-accessor-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::TestTryProbeStubCache()".as_ptr()),
    _m_line: 168,
    _m_column: 16,
});

pub static SOURCE_LOCATION_IMPL_27_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-api.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void TestContinuationPreservedEmbedderData_CppHeapExternal()".as_ptr()),
    _m_line: 32941,
    _m_column: 50,
});

pub static SOURCE_LOCATION_IMPL_31_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-api.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void TestCppHeapExternal()".as_ptr()),
    _m_line: 32896,
    _m_column: 52,
});

pub static SOURCE_LOCATION_IMPL_155_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-api.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void TestCppHeapExternal()".as_ptr()),
    _m_line: 32899,
    _m_column: 51,
});

pub static SOURCE_LOCATION_IMPL_149_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-api.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void TestEmbedderDataAlignedPointersV2_CppHeapPointer()".as_ptr()),
    _m_line: 33046,
    _m_column: 50,
});

pub static SOURCE_LOCATION_IMPL_74_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-api.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void TestEmbedderDataAlignedPointers_CppHeapPointer()".as_ptr()),
    _m_line: 32979,
    _m_column: 50,
});

pub static SOURCE_LOCATION_IMPL_161_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-api.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void TestFunctionTemplateCallbackDataV2_CppHeapExternal()".as_ptr()),
    _m_line: 33106,
    _m_column: 54,
});

pub static SOURCE_LOCATION_IMPL_114_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-api.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void TestInternalFieldsAlignedPointers()".as_ptr()),
    _m_line: 3399,
    _m_column: 48,
});

pub static SOURCE_LOCATION_IMPL_163_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-api.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void TestPropertyCallbackInfoDataV2_CppHeapExternal()".as_ptr()),
    _m_line: 33200,
    _m_column: 54,
});

pub static SOURCE_LOCATION_IMPL_148_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"auto v8::internal::compiler::(anonymous namespace)::CallFunctionWithStackPointerChecks(Isolate *, Handle<Object>, Handle<JSAny>, Handle<JSAny>, v8::internal::Handle<v8::internal::Smi>, v8::internal::Handle<v8::internal::Smi>, v8::internal::Handle<v8::internal::Smi>, v8::internal::Handle<v8::internal::Smi>)::(lambda)::operator()(TNode<IntPtrT>) const".as_ptr()), _m_line: 2305, _m_column: 78 });

pub static SOURCE_LOCATION_IMPL_145_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::CallFunctionWithStackPointerChecks(Isolate *, Handle<Object>, Handle<JSAny>, Handle<JSAny>, Args...) [Args = <v8::internal::Handle<v8::internal::Smi>, v8::internal::Handle<v8::internal::Smi>, v8::internal::Handle<v8::internal::Smi>, v8::internal::Handle<v8::internal::Smi>>]".as_ptr()), _m_line: 2279, _m_column: 32 });

pub static SOURCE_LOCATION_IMPL_87_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::compiler::(anonymous namespace)::TestCallJumpBuiltin(CallJumpMode, BuiltinCallJumpMode)"
            .as_ptr(),
    ),
    _m_line: 4043,
    _m_column: 18,
});

pub static SOURCE_LOCATION_IMPL_11_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestDictionaryAllocation(CSAAllocator<Dictionary>, Allocator<Dictionary>, int) [Dictionary = v8::internal::NameDictionary]".as_ptr()), _m_line: 2136, _m_column: 23 });

pub static SOURCE_LOCATION_IMPL_75_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestDictionaryAllocation(CSAAllocator<Dictionary>, Allocator<Dictionary>, int) [Dictionary = v8::internal::OrderedHashMap]".as_ptr()), _m_line: 2136, _m_column: 23 });

pub static SOURCE_LOCATION_IMPL_76_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestDictionaryAllocation(CSAAllocator<Dictionary>, Allocator<Dictionary>, int) [Dictionary = v8::internal::OrderedHashSet]".as_ptr()), _m_line: 2136, _m_column: 23 });

pub static SOURCE_LOCATION_IMPL_37_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestDictionaryAllocation(CSAAllocator<Dictionary>, Allocator<Dictionary>, int) [Dictionary = v8::internal::OrderedNameDictionary]".as_ptr()), _m_line: 2136, _m_column: 23 });

pub static SOURCE_LOCATION_IMPL_98_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestEntryToIndex() [Dictionary = v8::internal::GlobalDictionary]".as_ptr()), _m_line: 936, _m_column: 41 });

pub static SOURCE_LOCATION_IMPL_97_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestEntryToIndex() [Dictionary = v8::internal::NameDictionary]".as_ptr()), _m_line: 936, _m_column: 41 });

pub static SOURCE_LOCATION_IMPL_150_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestNameDictionaryLookup() [Dictionary = v8::internal::GlobalDictionary]".as_ptr()), _m_line: 970, _m_column: 25 });

pub static SOURCE_LOCATION_IMPL_132_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestNameDictionaryLookup() [Dictionary = v8::internal::GlobalDictionary]".as_ptr()), _m_line: 971, _m_column: 26 });

pub static SOURCE_LOCATION_IMPL_88_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestNameDictionaryLookup() [Dictionary = v8::internal::GlobalDictionary]".as_ptr()), _m_line: 972, _m_column: 30 });

pub static SOURCE_LOCATION_IMPL_56_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestNameDictionaryLookup() [Dictionary = v8::internal::GlobalDictionary]".as_ptr()), _m_line: 973, _m_column: 27 });

pub static SOURCE_LOCATION_IMPL_106_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestNameDictionaryLookup() [Dictionary = v8::internal::GlobalDictionary]".as_ptr()), _m_line: 983, _m_column: 11 });

pub static SOURCE_LOCATION_IMPL_24_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestNameDictionaryLookup() [Dictionary = v8::internal::GlobalDictionary]".as_ptr()), _m_line: 991, _m_column: 11 });

pub static SOURCE_LOCATION_IMPL_162_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestNameDictionaryLookup() [Dictionary = v8::internal::NameDictionary]".as_ptr()), _m_line: 970, _m_column: 25 });

pub static SOURCE_LOCATION_IMPL_115_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestNameDictionaryLookup() [Dictionary = v8::internal::NameDictionary]".as_ptr()), _m_line: 971, _m_column: 26 });

pub static SOURCE_LOCATION_IMPL_28_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestNameDictionaryLookup() [Dictionary = v8::internal::NameDictionary]".as_ptr()), _m_line: 972, _m_column: 30 });

pub static SOURCE_LOCATION_IMPL_32_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestNameDictionaryLookup() [Dictionary = v8::internal::NameDictionary]".as_ptr()), _m_line: 973, _m_column: 27 });

pub static SOURCE_LOCATION_IMPL_81_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestNameDictionaryLookup() [Dictionary = v8::internal::NameDictionary]".as_ptr()), _m_line: 983, _m_column: 11 });

pub static SOURCE_LOCATION_IMPL_12_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl { _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()), _m_function_name: Ptr::new(c"void v8::internal::compiler::(anonymous namespace)::TestNameDictionaryLookup() [Dictionary = v8::internal::NameDictionary]".as_ptr()), _m_line: 991, _m_column: 11 });

pub static SOURCE_LOCATION_IMPL_70_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestAllocateJSObjectFromMap()".as_ptr()),
    _m_line: 1987,
    _m_column: 18,
});

pub static SOURCE_LOCATION_IMPL_57_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestAllocateJSObjectFromMap()".as_ptr()),
    _m_line: 1988,
    _m_column: 25,
});

pub static SOURCE_LOCATION_IMPL_90_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestAllocateJSObjectFromMap()".as_ptr()),
    _m_line: 1989,
    _m_column: 23,
});

pub static SOURCE_LOCATION_IMPL_91_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestAllocationFoldingCSA()".as_ptr()),
    _m_line: 2068,
    _m_column: 42,
});

pub static SOURCE_LOCATION_IMPL_10_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestArguments()".as_ptr()),
    _m_line: 2541,
    _m_column: 73,
});

pub static SOURCE_LOCATION_IMPL_8_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestArguments()".as_ptr()),
    _m_line: 2542,
    _m_column: 73,
});

pub static SOURCE_LOCATION_IMPL_18_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestArguments()".as_ptr()),
    _m_line: 2543,
    _m_column: 73,
});

pub static SOURCE_LOCATION_IMPL_96_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestBranchIfNumberRelationalComparison()".as_ptr()),
    _m_line: 3550,
    _m_column: 43,
});

pub static SOURCE_LOCATION_IMPL_123_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestBranchIfNumberRelationalComparison()".as_ptr()),
    _m_line: 3551,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_52_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestCallBuiltin()".as_ptr()),
    _m_line: 2705,
    _m_column: 23,
});

pub static SOURCE_LOCATION_IMPL_108_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestCallBuiltin()".as_ptr()),
    _m_line: 2706,
    _m_column: 19,
});

pub static SOURCE_LOCATION_IMPL_112_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestCloneEmptyFixedArray()".as_ptr()),
    _m_line: 3726,
    _m_column: 34,
});

pub static SOURCE_LOCATION_IMPL_110_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestCloneFixedArray()".as_ptr()),
    _m_line: 3743,
    _m_column: 34,
});

pub static SOURCE_LOCATION_IMPL_129_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestCloneFixedArrayCOW()".as_ptr()),
    _m_line: 3765,
    _m_column: 34,
});

pub static SOURCE_LOCATION_IMPL_6_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestComputeIntegerHash()".as_ptr()),
    _m_line: 630,
    _m_column: 40,
});

pub static SOURCE_LOCATION_IMPL_141_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestConvertAndClampRelativeIndex()".as_ptr()),
    _m_line: 466,
    _m_column: 20,
});

pub static SOURCE_LOCATION_IMPL_77_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestConvertAndClampRelativeIndex()".as_ptr()),
    _m_line: 467,
    _m_column: 28,
});

pub static SOURCE_LOCATION_IMPL_143_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestConvertAndClampRelativeIndex()".as_ptr()),
    _m_line: 468,
    _m_column: 38,
});

pub static SOURCE_LOCATION_IMPL_15_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestExtractFixedArrayCOWForceCopy()".as_ptr()),
    _m_line: 3786,
    _m_column: 36,
});

pub static SOURCE_LOCATION_IMPL_102_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestExtractFixedArraySimple()".as_ptr()),
    _m_line: 3816,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_92_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestExtractFixedArraySimple()".as_ptr()),
    _m_line: 3817,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_59_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestExtractFixedArraySimple()".as_ptr()),
    _m_line: 3819,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_144_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestExtractFixedArraySimpleIntPtrConstant()".as_ptr()),
    _m_line: 3874,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_124_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::compiler::TestExtractFixedArraySimpleIntPtrConstantNoDoubles()".as_ptr(),
    ),
    _m_line: 3897,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_50_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestExtractFixedArraySimpleIntPtrParameters()".as_ptr()),
    _m_line: 3918,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_93_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestExtractFixedArraySimpleIntPtrParameters()".as_ptr()),
    _m_line: 3919,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_158_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestExtractFixedArraySimpleIntPtrParameters()".as_ptr()),
    _m_line: 3920,
    _m_column: 36,
});

pub static SOURCE_LOCATION_IMPL_111_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestExtractFixedArraySimpleSmiConstant()".as_ptr()),
    _m_line: 3848,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_40_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::compiler::TestInstructionSchedulingCallerSavedRegisters()".as_ptr(),
    ),
    _m_line: 4104,
    _m_column: 37,
});

pub static SOURCE_LOCATION_IMPL_47_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestIntPtrMulHigh()".as_ptr()),
    _m_line: 4516,
    _m_column: 35,
});

pub static SOURCE_LOCATION_IMPL_140_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestIntPtrMulWithOverflow()".as_ptr()),
    _m_line: 4602,
    _m_column: 37,
});

pub static SOURCE_LOCATION_IMPL_95_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestIntPtrMulWithOverflow()".as_ptr()),
    _m_line: 4622,
    _m_column: 37,
});

pub static SOURCE_LOCATION_IMPL_20_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestIsDoubleElementsKind()".as_ptr()),
    _m_line: 3987,
    _m_column: 47,
});

pub static SOURCE_LOCATION_IMPL_128_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestIsNumberArrayIndex()".as_ptr()),
    _m_line: 3578,
    _m_column: 21,
});

pub static SOURCE_LOCATION_IMPL_118_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestIsPrivateSymbol()".as_ptr()),
    _m_line: 2987,
    _m_column: 19,
});

pub static SOURCE_LOCATION_IMPL_45_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestIsSymbol()".as_ptr()),
    _m_line: 2968,
    _m_column: 19,
});

pub static SOURCE_LOCATION_IMPL_157_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestIsWhiteSpaceOrLineTerminator()".as_ptr()),
    _m_line: 3522,
    _m_column: 58,
});

pub static SOURCE_LOCATION_IMPL_55_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestJSFunction()".as_ptr()),
    _m_line: 613,
    _m_column: 53,
});

pub static SOURCE_LOCATION_IMPL_164_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestJSFunction()".as_ptr()),
    _m_line: 614,
    _m_column: 53,
});

pub static SOURCE_LOCATION_IMPL_130_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestLoadJSArrayElementsMap()".as_ptr()),
    _m_line: 3496,
    _m_column: 41,
});

pub static SOURCE_LOCATION_IMPL_42_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNewElementsCapacity()".as_ptr()),
    _m_line: 3085,
    _m_column: 51,
});

pub static SOURCE_LOCATION_IMPL_136_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNewPromiseCapability()".as_ptr()),
    _m_line: 3265,
    _m_column: 26,
});

pub static SOURCE_LOCATION_IMPL_159_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberAddSub()".as_ptr()),
    _m_line: 3682,
    _m_column: 28,
});

pub static SOURCE_LOCATION_IMPL_3_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberAddSub()".as_ptr()),
    _m_line: 3682,
    _m_column: 52,
});

pub static SOURCE_LOCATION_IMPL_60_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberAddSub()".as_ptr()),
    _m_line: 3689,
    _m_column: 28,
});

pub static SOURCE_LOCATION_IMPL_9_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberAddSub()".as_ptr()),
    _m_line: 3689,
    _m_column: 52,
});

pub static SOURCE_LOCATION_IMPL_137_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberDictionaryLookup()".as_ptr()),
    _m_line: 1075,
    _m_column: 25,
});

pub static SOURCE_LOCATION_IMPL_49_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberDictionaryLookup()".as_ptr()),
    _m_line: 1076,
    _m_column: 39,
});

pub static SOURCE_LOCATION_IMPL_33_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberDictionaryLookup()".as_ptr()),
    _m_line: 1077,
    _m_column: 30,
});

pub static SOURCE_LOCATION_IMPL_71_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberDictionaryLookup()".as_ptr()),
    _m_line: 1078,
    _m_column: 27,
});

pub static SOURCE_LOCATION_IMPL_82_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberDictionaryLookup()".as_ptr()),
    _m_line: 1088,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_63_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberDictionaryLookup()".as_ptr()),
    _m_line: 1095,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_43_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberMinMax()".as_ptr()),
    _m_line: 3626,
    _m_column: 28,
});

pub static SOURCE_LOCATION_IMPL_80_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberMinMax()".as_ptr()),
    _m_line: 3626,
    _m_column: 52,
});

pub static SOURCE_LOCATION_IMPL_73_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberMinMax()".as_ptr()),
    _m_line: 3633,
    _m_column: 28,
});

pub static SOURCE_LOCATION_IMPL_151_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberMinMax()".as_ptr()),
    _m_line: 3633,
    _m_column: 52,
});

pub static SOURCE_LOCATION_IMPL_104_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestNumberToString()".as_ptr()),
    _m_line: 252,
    _m_column: 20,
});

pub static SOURCE_LOCATION_IMPL_13_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestOneToOneByteStringCopy()".as_ptr()),
    _m_line: 2436,
    _m_column: 36,
});

pub static SOURCE_LOCATION_IMPL_72_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestOneToOneByteStringCopy()".as_ptr()),
    _m_line: 2436,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_146_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestOneToOneByteStringCopyNonZeroStart()".as_ptr()),
    _m_line: 2469,
    _m_column: 36,
});

pub static SOURCE_LOCATION_IMPL_121_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestOneToOneByteStringCopyNonZeroStart()".as_ptr()),
    _m_line: 2469,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_61_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestOneToTwoByteStringCopy()".as_ptr()),
    _m_line: 2403,
    _m_column: 36,
});

pub static SOURCE_LOCATION_IMPL_125_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestOneToTwoByteStringCopy()".as_ptr()),
    _m_line: 2403,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_122_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::compiler::TestPopAndReturnFromJSBuiltinWithStackParameters()".as_ptr(),
    ),
    _m_line: 2209,
    _m_column: 33,
});

pub static SOURCE_LOCATION_IMPL_126_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::compiler::TestPopAndReturnFromTFCBuiltinWithStackParameters()".as_ptr(),
    ),
    _m_line: 2232,
    _m_column: 33,
});

pub static SOURCE_LOCATION_IMPL_35_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestSingleInputPhiElimination()".as_ptr()),
    _m_line: 3964,
    _m_column: 15,
});

pub static SOURCE_LOCATION_IMPL_85_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestSingleInputPhiElimination()".as_ptr()),
    _m_line: 3965,
    _m_column: 15,
});

pub static SOURCE_LOCATION_IMPL_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestSingleInputPhiElimination()".as_ptr()),
    _m_line: 3966,
    _m_column: 16,
});

pub static SOURCE_LOCATION_IMPL_94_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestSingleInputPhiElimination()".as_ptr()),
    _m_line: 3966,
    _m_column: 30,
});

pub static SOURCE_LOCATION_IMPL_103_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestSingleInputPhiElimination()".as_ptr()),
    _m_line: 3966,
    _m_column: 54,
});

pub static SOURCE_LOCATION_IMPL_67_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestSingleInputPhiElimination()".as_ptr()),
    _m_line: 3969,
    _m_column: 15,
});

pub static SOURCE_LOCATION_IMPL_66_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestSingleInputPhiElimination()".as_ptr()),
    _m_line: 3970,
    _m_column: 15,
});

pub static SOURCE_LOCATION_IMPL_58_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestStoreRawArgument()".as_ptr()),
    _m_line: 149,
    _m_column: 32,
});

pub static SOURCE_LOCATION_IMPL_100_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTailCallBuiltin()".as_ptr()),
    _m_line: 2733,
    _m_column: 23,
});

pub static SOURCE_LOCATION_IMPL_107_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTailCallBuiltin()".as_ptr()),
    _m_line: 2734,
    _m_column: 19,
});

pub static SOURCE_LOCATION_IMPL_113_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestToString()".as_ptr()),
    _m_line: 653,
    _m_column: 56,
});

pub static SOURCE_LOCATION_IMPL_138_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestToUint32()".as_ptr()),
    _m_line: 345,
    _m_column: 20,
});

pub static SOURCE_LOCATION_IMPL_105_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::compiler::TestTransitionLookup()::TempAssembler::Generate()".as_ptr(),
    ),
    _m_line: 1165,
    _m_column: 26,
});

pub static SOURCE_LOCATION_IMPL_83_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::compiler::TestTransitionLookup()::TempAssembler::Generate()".as_ptr(),
    ),
    _m_line: 1166,
    _m_column: 19,
});

pub static SOURCE_LOCATION_IMPL_116_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::compiler::TestTransitionLookup()::TempAssembler::Generate()".as_ptr(),
    ),
    _m_line: 1167,
    _m_column: 30,
});

pub static SOURCE_LOCATION_IMPL_19_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::compiler::TestTransitionLookup()::TempAssembler::Generate()".as_ptr(),
    ),
    _m_line: 1168,
    _m_column: 27,
});

pub static SOURCE_LOCATION_IMPL_127_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::compiler::TestTransitionLookup()::TempAssembler::Generate()".as_ptr(),
    ),
    _m_line: 1178,
    _m_column: 17,
});

pub static SOURCE_LOCATION_IMPL_62_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::compiler::TestTransitionLookup()::TempAssembler::Generate()".as_ptr(),
    ),
    _m_line: 1179,
    _m_column: 14,
});

pub static SOURCE_LOCATION_IMPL_68_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(
        c"void v8::internal::compiler::TestTransitionLookup()::TempAssembler::Generate()".as_ptr(),
    ),
    _m_line: 1183,
    _m_column: 14,
});

pub static SOURCE_LOCATION_IMPL_29_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryGetOwnProperty()".as_ptr()),
    _m_line: 1537,
    _m_column: 21,
});

pub static SOURCE_LOCATION_IMPL_79_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryGetOwnProperty()".as_ptr()),
    _m_line: 1538,
    _m_column: 26,
});

pub static SOURCE_LOCATION_IMPL_120_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryHasOwnProperty()".as_ptr()),
    _m_line: 1340,
    _m_column: 21,
});

pub static SOURCE_LOCATION_IMPL_165_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryHasOwnProperty()".as_ptr()),
    _m_line: 1341,
    _m_column: 26,
});

pub static SOURCE_LOCATION_IMPL_51_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryHasOwnProperty()".as_ptr()),
    _m_line: 1355,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_142_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryHasOwnProperty()".as_ptr()),
    _m_line: 1360,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_26_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryHasOwnProperty()".as_ptr()),
    _m_line: 1365,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_48_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryLookupElement()".as_ptr()),
    _m_line: 1758,
    _m_column: 21,
});

pub static SOURCE_LOCATION_IMPL_84_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryLookupElement()".as_ptr()),
    _m_line: 1759,
    _m_column: 41,
});

pub static SOURCE_LOCATION_IMPL_109_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryLookupElement()".as_ptr()),
    _m_line: 1773,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_119_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryLookupElement()".as_ptr()),
    _m_line: 1778,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_99_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryLookupElement()".as_ptr()),
    _m_line: 1783,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_16_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryLookupElement()".as_ptr()),
    _m_line: 1788,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_54_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryToName()".as_ptr()),
    _m_line: 715,
    _m_column: 18,
});

pub static SOURCE_LOCATION_IMPL_152_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryToName()".as_ptr()),
    _m_line: 717,
    _m_column: 27,
});

pub static SOURCE_LOCATION_IMPL_17_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryToName()".as_ptr()),
    _m_line: 730,
    _m_column: 21,
});

pub static SOURCE_LOCATION_IMPL_25_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryToName()".as_ptr()),
    _m_line: 755,
    _m_column: 21,
});

pub static SOURCE_LOCATION_IMPL_38_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryToName()".as_ptr()),
    _m_line: 758,
    _m_column: 18,
});

pub static SOURCE_LOCATION_IMPL_89_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTryToName()".as_ptr()),
    _m_line: 764,
    _m_column: 11,
});

pub static SOURCE_LOCATION_IMPL_101_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTwoToTwoByteStringCopy()".as_ptr()),
    _m_line: 2499,
    _m_column: 36,
});

pub static SOURCE_LOCATION_IMPL_65_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTwoToTwoByteStringCopy()".as_ptr()),
    _m_line: 2499,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_64_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestUintPtrMulHigh()".as_ptr()),
    _m_line: 4556,
    _m_column: 35,
});

pub static SOURCE_LOCATION_IMPL_36_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestWasmTaggedNonSmiToInt32()".as_ptr()),
    _m_line: 4199,
    _m_column: 22,
});

pub static SOURCE_LOCATION_IMPL_21_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/test-code-stub-assembler.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestWasmTaggedToFloat64()".as_ptr()),
    _m_line: 4335,
    _m_column: 22,
});

pub static SOURCE_LOCATION_IMPL_2_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldInit()".as_ptr()),
    _m_line: 653,
    _m_column: 58,
});

pub static SOURCE_LOCATION_IMPL_5_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldInit()".as_ptr()),
    _m_line: 655,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_154_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldInit()".as_ptr()),
    _m_line: 657,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_133_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldInit()".as_ptr()),
    _m_line: 659,
    _m_column: 58,
});

pub static SOURCE_LOCATION_IMPL_23_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldLoad()".as_ptr()),
    _m_line: 590,
    _m_column: 59,
});

pub static SOURCE_LOCATION_IMPL_4_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldLoad()".as_ptr()),
    _m_line: 592,
    _m_column: 58,
});

pub static SOURCE_LOCATION_IMPL_7_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldLoad()".as_ptr()),
    _m_line: 594,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_131_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldLoad()".as_ptr()),
    _m_line: 596,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_86_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldLoad()".as_ptr()),
    _m_line: 598,
    _m_column: 58,
});

pub static SOURCE_LOCATION_IMPL_135_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldMultipleFlags()".as_ptr()),
    _m_line: 715,
    _m_column: 58,
});

pub static SOURCE_LOCATION_IMPL_22_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldMultipleFlags()".as_ptr()),
    _m_line: 716,
    _m_column: 38,
});

pub static SOURCE_LOCATION_IMPL_153_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldMultipleFlags()".as_ptr()),
    _m_line: 718,
    _m_column: 58,
});

pub static SOURCE_LOCATION_IMPL_156_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldStore()".as_ptr()),
    _m_line: 630,
    _m_column: 59,
});

pub static SOURCE_LOCATION_IMPL_46_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldUintptrOps()".as_ptr()),
    _m_line: 690,
    _m_column: 60,
});

pub static SOURCE_LOCATION_IMPL_53_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestBitFieldUintptrOps()".as_ptr()),
    _m_line: 692,
    _m_column: 56,
});

pub static SOURCE_LOCATION_IMPL_34_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestNodePower()".as_ptr()),
    _m_line: 948,
    _m_column: 42,
});

pub static SOURCE_LOCATION_IMPL_39_VALUE: rt::Const<source_location_impl> = rt::Const::new(source_location_impl {
    _m_file_name: Ptr::new(c"../../test/cctest/torque/test-torque.cc".as_ptr()),
    _m_function_name: Ptr::new(c"void v8::internal::compiler::TestTestTernaryOperator()".as_ptr()),
    _m_line: 163,
    _m_column: 24,
});
