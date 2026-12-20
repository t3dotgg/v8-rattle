// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-stub-assembler-inl.h, src/codegen/code-stub-assembler.cc, src/codegen/code-stub-assembler.h
// What libv8.so has in another form than src/codegen/code_stub_assembler.rs, or alone.

use super::*;
use crate::test_::cctest::test_api;

impl<A: Copy> test_api::Call<TNode<A>, 0, (), ()> for SelectConstantClosure<A> {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<A> { SelectConstantClosure::<A>::call(this) }
}

impl<A: Copy> test_api::Call<TNode<A>, 0, (), ()> for SelectConstantClosure_2<A> {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<A> { SelectConstantClosure_2::<A>::call(this) }
}

rt::forward!(RelationalComparisonClosure as test_api::Call<TNode<Context>, 0, (), ()>: call(this: *const Self) -> TNode<Context> = Self::call);

rt::forward!(EqualClosure as test_api::Call<TNode<Context>, 0, (), ()>: call(this: *const Self) -> TNode<Context> = Self::call);

rt::forward!(CodeStubAssemblerTaggedDoesntHaveInstanceTypeClosure_2 as test_api::Call<TNode<BoolT>, 0, (), ()>: call(this: *const Self) -> TNode<BoolT> = Self::call);

rt::forward!(CodeStubAssemblerMapUsedInstanceSizeInWordsClosure as test_api::Call<TNode<IntPtrT>, 0, (), ()>: call(this: *const Self) -> TNode<IntPtrT> = Self::call);

rt::forward!(CodeStubAssemblerLoadMapBackPointerClosure as test_api::Call<TNode<HeapObject>, 0, (), ()>: call(this: *const Self) -> TNode<HeapObject> = Self::call);

rt::forward!(CodeStubAssemblerGetFunctionContextSlotInitialValueClosure_2 as test_api::Call<TNode<IntPtrT>, 0, (), ()>: call(this: *const Self) -> TNode<IntPtrT> = Self::call);

rt::forward!(ToNumberClosure as test_api::Call<TNode<Context>, 0, (), ()>: call(this: *const Self) -> TNode<Context> = Self::call);

rt::forward!(CodeStubAssemblerTransitionElementsKindClosure_2 as test_api::Call<TNode<IntPtrT>, 0, (), ()>: call(this: *const Self) -> TNode<IntPtrT> = Self::call);

rt::forward!(CodeStubAssemblerGetResultValueForHoleClosure as test_api::Call<TNode<JSAny>, 0, (), ()>: call(this: *const Self) -> TNode<JSAny> = Self::call);
