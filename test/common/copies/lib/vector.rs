//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/vector.h

use std::marker::PhantomData;
use crate::lib::algorithm::lexicographical_compare_three_way;
use crate::lib::compare::{SYNTH_THREE_WAY, strong_ordering};
use crate::lib::filesystem::path;
use crate::lib::iterator::{__wrap_iter, istreambuf_iterator, sub_wrap_iter};
use crate::lib::memory::{__temp_value, allocator};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::string;
use crate::lib::utility::{__exception_guard_noexceptions, __make_exception_guard};
use crate::lib::vector::{
    GlobalTrace, MemoryTrace, VectorConstructTransactionEditTypeAllocator, VectorConstructTransactionEditTypeVector,
    VectorConstructTransactionExpectationBase, VectorConstructTransactionF64Vector, VectorConstructTransactionPath,
    VectorConstructTransactionSomeObject, VectorConstructTransactionTestSuite,
    VectorConstructTransactionV8URLBreakpoint, VectorConstructTransactionWasmValuePair,
    VectorConstructTransactionWasmValueVariant, VectorDestroyVectorJsType, VectorEditType, VectorExpectationBase,
    VectorF64Vector, VectorSetupGlobalTask, VectorWasmValuePair, VectorWasmValueVariant, __vector_layout, vector,
};
use crate::test_::common::copies::lib::iterator::eq;
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::tools::wasm::module_inspector::InstructionStatisticsEntry;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn cmp(__x: Ptr<vector<u16, allocator<u16>>>, __y: Ptr<vector<u16, allocator<u16>>>) -> strong_ordering {
    lexicographical_compare_three_way(__x.begin(), __x.end(), __y.begin(), __y.end(), SYNTH_THREE_WAY)
}

impl rt::Destroy for VectorConstructTransactionExpectationBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionExpectationBase) {
        VectorConstructTransactionExpectationBase::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSomeObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSomeObject) {
        VectorConstructTransactionSomeObject::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionPath {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionPath) { VectorConstructTransactionPath::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionWasmValuePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmValuePair) {
        VectorConstructTransactionWasmValuePair::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionWasmValueVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionWasmValueVariant) {
        VectorConstructTransactionWasmValueVariant::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionF64Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionF64Vector) {
        VectorConstructTransactionF64Vector::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionEditTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionEditTypeVector) {
        VectorConstructTransactionEditTypeVector::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTestSuite {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTestSuite) {
        VectorConstructTransactionTestSuite::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionEditTypeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionEditTypeAllocator) {
        VectorConstructTransactionEditTypeAllocator::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionV8URLBreakpoint {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionV8URLBreakpoint) {
        VectorConstructTransactionV8URLBreakpoint::destroy(&*this)
    }
}

impl vector<u8, allocator<u8>> {
    #[inline]
    pub unsafe fn with_first(__first: istreambuf_iterator, __last: istreambuf_iterator) -> Self {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        this.__init_with_sentinel(__first, __last);
        this
    }

    #[inline]
    pub unsafe fn __init_with_sentinel(&self, __first: istreambuf_iterator, __last: istreambuf_iterator) {
        rt::local!(__exception_guard_noexceptions<VectorDestroyVectorJsType>, mut guard = __make_exception_guard::<VectorDestroyVectorJsType, __exception_guard_noexceptions<VectorDestroyVectorJsType>>(VectorDestroyVectorJsType::new(self.p())));
        while !eq(__first.p(), __last.p()) {
            self.emplace_back_with_arg::<i8, _>(__first.deref());
            __first.inc();
        }
        guard.__complete();
    }
}

impl rt::Destroy for vector<Ptr<ExpectationBase>, allocator<Ptr<ExpectationBase>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<ExpectationBase>, allocator<Ptr<ExpectationBase>>>) {
        vector::<Ptr<ExpectationBase>, allocator<Ptr<ExpectationBase>>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<SomeObject, allocator<SomeObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SomeObject, allocator<SomeObject>>) {
        vector::<SomeObject, allocator<SomeObject>>::destroy(&*this)
    }
}

impl rt::Destroy for vector<path, allocator<path>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<path, allocator<path>>) { vector::<path, allocator<path>>::destroy_2(&*this) }
}

impl rt::Destroy for VectorWasmValuePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmValuePair) { VectorWasmValuePair::destroy(&*this) }
}

impl rt::Destroy for VectorExpectationBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorExpectationBase) { VectorExpectationBase::destroy_2(&*this) }
}

impl rt::Destroy for VectorSetupGlobalTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSetupGlobalTask) { VectorSetupGlobalTask::destroy_2(&*this) }
}

impl rt::Destroy for VectorWasmValueVariant {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorWasmValueVariant) { VectorWasmValueVariant::destroy(&*this) }
}

impl rt::Destroy for VectorF64Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorF64Vector) { VectorF64Vector::destroy_2(&*this) }
}

impl rt::Destroy for VectorEditType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEditType) { VectorEditType::destroy_2(&*this) }
}

impl rt::Destroy for vector<EditType, allocator<EditType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EditType, allocator<EditType>>) {
        vector::<EditType, allocator<EditType>>::destroy(&*this)
    }
}

impl rt::Destroy for GlobalTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalTrace) { GlobalTrace::destroy(&*this) }
}

impl rt::Destroy for vector<InstructionStatisticsEntry, allocator<InstructionStatisticsEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<InstructionStatisticsEntry, allocator<InstructionStatisticsEntry>>) {
        vector::<InstructionStatisticsEntry, allocator<InstructionStatisticsEntry>>::destroy(&*this)
    }
}

impl rt::Destroy for MemoryTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryTrace) { MemoryTrace::destroy(&*this) }
}

impl vector<string, allocator<string>> {
    #[inline]
    pub unsafe fn emplace_string_2(
        &self,
        __position: __wrap_iter<Ptr<string>>,
        __args: Ptr<string>,
    ) -> __wrap_iter<Ptr<string>> {
        let mut p = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity(__args);
            } else {
                rt::object!(
                    __temp_value<string>,
                    tmp = __temp_value::<string>::construct::<string, Ptr<string>>(self.__layout.__alloc_mut(), __args)
                );
                self.__move_range(p, end, p.add(1));
                p.assign_move(tmp.get());
            }
        } else {
            rt::scoped!(
                __split_buffer<string>,
                v = __split_buffer::new(
                    self.__recommend(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back(__args);
            p = self.__layout.__relocate_with_pivot(v.p(), p);
        }
        self.__make_iter(p)
    }
}
