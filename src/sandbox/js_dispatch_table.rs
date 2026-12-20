// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/js-dispatch-table-inl.h, src/sandbox/js-dispatch-table.cc, src/sandbox/js-dispatch-table.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::{kHeapObjectTag, kNullAddress};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_JSDispatchHandle};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::builtins::builtins::{Builtins, TieringBuiltin, tiering_builtin};
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{kJSDispatchHandleShift, kSystemPointerSize};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::mark_compact::{
    MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2934,
    MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5703,
};
use crate::src::heap::read_only_promotion::ReadOnlyPromotionImpl_UpdatePointers_Lambda;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{Is_Code_Object, internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::sandbox::code_entrypoint_tag::kJSEntrypointTag;
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTable_Space, kInternalNullEntryIndex};
use crate::src::sandbox::segmented_table::{SegmentedTable, SegmentedTableBase};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::utils::utils::PrintF;

impl JSDispatchEntry {
    #[inline]
    pub unsafe fn MakeJSDispatchEntry(
        this: *mut Self,
        object: usize,
        entrypoint: usize,
        parameter_count: u16,
        mark_as_alive: bool,
    ) {
        let mut payload = parameter_count as usize;
        if mark_as_alive {
            payload |= Self::kMarkingBit;
        }
        __atomic_base_usize_0::store(&raw mut (*this).encoded_word_.base.base, payload, memory_order_relaxed);
        __atomic_base_usize_0::store(
            &raw mut (*this).code_object_.base.base,
            object | kHeapObjectTag as usize,
            memory_order_release,
        );
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"JSDispatchEntryMake".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
        );
        __atomic_base_usize_0::store(&raw mut (*this).entrypoint_.base.base, entrypoint, memory_order_release);
    }

    #[inline]
    pub unsafe fn GetEntrypoint(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).entrypoint_.base.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn GetCodePointer(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).code_object_.base.base,
            memory_order_acquire,
        )
    }

    #[inline]
    pub unsafe fn GetCode(this: *const Self) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<Code>(
            Tagged_Object::new_usize(Self::GetCodePointer(this)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetParameterCount(this: *const Self) -> u16 {
        rt::check!(!Self::IsFreelistOrUninitializedEntry(this), V8_Fatal, c"!IsFreelistOrUninitializedEntry()");
        let payload = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).encoded_word_.base.base,
            memory_order_relaxed,
        );
        (payload & Self::kParameterCountMask as usize) as u16
    }
}

impl JSDispatchTable {
    #[inline]
    pub unsafe fn GetCode(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) -> internal_Tagged_c3d49<Code, Tagged_HeapObject> {
        let index = Self::HandleToIndex(handle);
        JSDispatchEntry::GetCode(SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index))
    }

    #[inline]
    pub unsafe fn SetCodeNoWriteBarrier(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        new_code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        isolate: *mut Isolate,
    ) {
        Self::SetCodeAndEntrypointNoWriteBarrier(
            this,
            handle,
            new_code,
            Code::instruction_start(new_code.op_arrow()),
            isolate,
        );
    }

    #[inline]
    pub unsafe fn SetCode(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        new_code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        host: Tagged_HeapObject,
        isolate: *mut Isolate,
        mode: WriteBarrierMode,
    ) {
        Self::SetCodeNoWriteBarrier(this, handle, new_code, isolate);
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host, handle, mode);
    }

    #[inline]
    pub unsafe fn SetCodeKeepTieringRequestNoWriteBarrier(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        new_code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        isolate: *mut Isolate,
    ) {
        if Self::IsTieringRequested(this, handle) {
            Self::SetCodeAndEntrypointNoWriteBarrier(
                this,
                handle,
                new_code,
                Self::GetEntrypoint(this, handle),
                isolate,
            );
        } else {
            Self::SetCodeAndEntrypointNoWriteBarrier(
                this,
                handle,
                new_code,
                Code::instruction_start(new_code.op_arrow()),
                isolate,
            );
        }
    }

    #[inline]
    pub unsafe fn SetCodeKeepTieringRequest(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        new_code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        host: Tagged_HeapObject,
        isolate: *mut Isolate,
        mode: WriteBarrierMode,
    ) {
        Self::SetCodeKeepTieringRequestNoWriteBarrier(this, handle, new_code, isolate);
        WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host, handle, mode);
    }

    #[inline]
    pub unsafe fn SetCodeAndEntrypointNoWriteBarrier(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        new_code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        new_entrypoint: usize,
        isolate: *mut Isolate,
    ) {
        rt::check!(
            Self::IsCompatibleCode(new_code, Self::GetParameterCount(this, handle)),
            V8_Fatal,
            c"IsCompatibleCode(new_code, GetParameterCount(handle))"
        );
        let index = Self::HandleToIndex(handle);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".as_ptr()));
        JSDispatchEntry::SetCodeAndEntrypointPointer(
            SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index),
            new_code.base.base.ptr(),
            new_entrypoint,
            isolate,
        );
    }

    #[inline]
    pub unsafe fn SetTieringRequest(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        builtin: TieringBuiltin,
        isolate: *mut Isolate,
    ) {
        let index = Self::HandleToIndex(handle);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".as_ptr()));
        JSDispatchEntry::SetEntrypointPointer(
            SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index),
            *Isolate::builtin_entry_table(isolate).offset(builtin as u32 as isize),
        );
    }

    #[inline]
    pub unsafe fn IsTieringRequested(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> bool {
        let index = Self::HandleToIndex(handle);
        let entrypoint = JSDispatchEntry::GetEntrypoint(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ));
        let code_entrypoint = Code::instruction_start(
            JSDispatchEntry::GetCode(SegmentedTable::<JSDispatchEntry, 536870912>::at(
                &raw mut (*this).base.base,
                index,
            ))
            .op_arrow(),
        );
        code_entrypoint != entrypoint
    }

    #[inline]
    pub unsafe fn IsTieringRequested_TieringBuiltin(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        builtin: TieringBuiltin,
        isolate: *mut Isolate,
    ) -> bool {
        let index = Self::HandleToIndex(handle);
        let entrypoint = JSDispatchEntry::GetEntrypoint(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ));
        let code_entrypoint = Code::instruction_start(
            JSDispatchEntry::GetCode(SegmentedTable::<JSDispatchEntry, 536870912>::at(
                &raw mut (*this).base.base,
                index,
            ))
            .op_arrow(),
        );
        if entrypoint == code_entrypoint {
            return false;
        }
        entrypoint == EmbeddedData::InstructionStartOf(&EmbeddedData::FromBlob_Isolate_ptr(isolate), builtin)
    }

    #[inline]
    pub unsafe fn ResetTieringRequest(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) {
        let index = Self::HandleToIndex(handle);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".as_ptr()));
        JSDispatchEntry::SetEntrypointPointer(
            SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index),
            Code::instruction_start(
                JSDispatchEntry::GetCode(SegmentedTable::<JSDispatchEntry, 536870912>::at(
                    &raw mut (*this).base.base,
                    index,
                ))
                .op_arrow(),
            ),
        );
    }

    #[inline]
    pub unsafe fn AllocateAndInitializeEntry(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
        parameter_count: u16,
        new_code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        let mut res = Self::TryAllocateAndInitializeEntry(this, space, parameter_count, new_code);
        if res.__Cr_to_bool_const_b2e93() {
            return *optional_JSDispatchHandle::__Cr_op_deref_67575(&raw mut res);
        }
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"JSDispatchTable::AllocateAndInitializeEntry".as_ptr(),
            V8_kNoOOMDetails.p(),
        )
    }

    #[inline]
    pub unsafe fn TryAllocateAndInitializeEntry(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
        parameter_count: u16,
        new_code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) -> optional_JSDispatchHandle {
        rt::check!(
            Self::IsCompatibleCode(new_code, parameter_count),
            V8_Fatal,
            c"IsCompatibleCode(new_code, parameter_count)"
        );
        let mut maybe_index =
            ExternalEntityTable::<JSDispatchEntry, 536870912>::internal_TryAllocateEntry_Space_ptr_89db2(
                this as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
                space,
            );
        let index: u32 = if maybe_index.__Cr_to_bool_const_b2e93() {
            *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut maybe_index)
        } else {
            return optional_JSDispatchHandle::__Cr_new_0c043();
        };
        let entry = SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable initialize".as_ptr()));
        JSDispatchEntry::MakeJSDispatchEntry(
            entry,
            new_code.base.address(),
            Code::instruction_start(new_code.op_arrow()),
            parameter_count,
            ExternalEntityTable_Space::<JSDispatchEntry, 536870912>::allocate_black(space),
        );
        optional_JSDispatchHandle::__Cr_new_T_389_124fd(Self::IndexToHandle(index))
    }
}

impl JSDispatchEntry {
    #[inline]
    pub unsafe fn SetCodeAndEntrypointPointer(
        this: *mut Self,
        new_object: usize,
        new_entrypoint: usize,
        isolate: *mut Isolate,
    ) {
        __atomic_base_usize_0::store(&raw mut (*this).entrypoint_.base.base, new_entrypoint, memory_order_relaxed);
        __atomic_base_usize_0::store(&raw mut (*this).code_object_.base.base, new_object, memory_order_release);
    }

    #[inline]
    pub unsafe fn SetEntrypointPointer(this: *mut Self, new_entrypoint: usize) {
        __atomic_base_usize_0::store(&raw mut (*this).entrypoint_.base.base, new_entrypoint, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn MakeFreelistEntry(this: *mut Self, next_entry_index: u32) {
        let payload = Self::kFreeEntryTag | next_entry_index as usize;
        __atomic_base_usize_0::store(&raw mut (*this).entrypoint_.base.base, payload, memory_order_release);
        __atomic_base_usize_0::store(&raw mut (*this).code_object_.base.base, kNullAddress, memory_order_relaxed);
        __atomic_base_usize_0::store(
            &raw mut (*this).encoded_word_.base.base,
            Self::kParameterCountMask as usize,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn IsFreelistEntry_usize(this: *const Self, entrypoint: usize) -> bool {
        (entrypoint & Self::kFreeEntryTag) == Self::kFreeEntryTag
    }

    #[inline]
    pub unsafe fn IsFreelistEntry(this: *const Self) -> bool {
        let entrypoint = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).entrypoint_.base.base,
            memory_order_acquire,
        );
        Self::IsFreelistEntry_usize(this, entrypoint)
    }

    #[inline]
    pub unsafe fn IsFreelistOrUninitializedEntry(this: *const Self) -> bool {
        let entrypoint = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).entrypoint_.base.base,
            memory_order_acquire,
        );
        entrypoint == kNullAddress || Self::IsFreelistEntry_usize(this, entrypoint)
    }

    #[inline]
    pub unsafe fn GetNextFreelistEntryIndex(this: *const Self) -> __Cr_optional_15d95<u32> {
        let entrypoint = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).entrypoint_.base.base,
            memory_order_relaxed,
        );
        // The entry may have been concurrently claimed and overwritten by another
        // allocation, or corrupted from within the sandbox. Return nullopt so the
        // allocator's compare-exchange fails: a benign allocation race then retries,
        // while a corrupted entry that reaches a successful allocation is caught by
        // the CHECK_IMPLIES in TryAllocateEntryFromFreelist.
        if !Self::IsFreelistEntry_usize(this, entrypoint) {
            return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
        }
        let next_freelist_entry = entrypoint as u32;
        __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(next_freelist_entry)
    }

    #[inline]
    pub unsafe fn Mark(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_or_usize(
            &raw mut (*this).encoded_word_.base,
            Self::kMarkingBit,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn Unmark(this: *mut Self) {
        let mut value = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).encoded_word_.base.base,
            memory_order_relaxed,
        );
        value &= !Self::kMarkingBit;
        __atomic_base_usize_0::store(&raw mut (*this).encoded_word_.base.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn IsMarked(this: *const Self) -> bool {
        let value = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).encoded_word_.base.base,
            memory_order_relaxed,
        );
        (value & Self::kMarkingBit) != 0
    }
}

impl JSDispatchTable {
    #[inline]
    pub unsafe fn GetEntrypoint(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> usize {
        let index = Self::HandleToIndex(handle);
        JSDispatchEntry::GetEntrypoint(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ))
    }

    #[inline]
    pub unsafe fn GetCodeAddress(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> usize {
        let index = Self::HandleToIndex(handle);
        let ptr = JSDispatchEntry::GetCodePointer(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ));
        ptr
    }

    #[inline]
    pub unsafe fn GetParameterCount(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> u16 {
        let index = Self::HandleToIndex(handle);
        JSDispatchEntry::GetParameterCount(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ))
    }

    #[inline]
    pub unsafe fn Mark(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) {
        let index = Self::HandleToIndex(handle);
        // The read-only space is immortal and cannot be written to.
        if index < ExternalEntityTable::<JSDispatchEntry, 536870912>::internal_kEndOfReadOnlyIndex_cf505 {
            return;
        }
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable write".as_ptr()));
        JSDispatchEntry::Mark(SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index));
    }

    #[inline]
    pub unsafe fn IsMarked(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> bool {
        let index = Self::HandleToIndex(handle);
        // The read-only space is immortal and always considered alive.
        if index < ExternalEntityTable::<JSDispatchEntry, 536870912>::internal_kEndOfReadOnlyIndex_cf505 {
            return true;
        }
        JSDispatchEntry::IsMarked(SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index))
    }

    pub unsafe fn internal_IterateActiveEntriesIn_Lambda_Space_ptr_Lambda_453_fd993(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
        mut callback: MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5703,
    ) {
        ExternalEntityTable::<JSDispatchEntry, 536870912>::internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_dd64b(
            this as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            space,
            JSDispatchTable_IterateActiveEntriesIn_Lambda::<
                MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5703,
            > {
                this_: this,
                callback: &raw mut callback,
            },
        );
    }

    pub unsafe fn internal_IterateActiveEntriesIn_Lambda_Space_ptr_Lambda_453_ec271(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
        mut callback: ReadOnlyPromotionImpl_UpdatePointers_Lambda,
    ) {
        ExternalEntityTable::<JSDispatchEntry, 536870912>::internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_eed16(
            this as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            space,
            JSDispatchTable_IterateActiveEntriesIn_Lambda::<ReadOnlyPromotionImpl_UpdatePointers_Lambda> {
                this_: this,
                callback: &raw mut callback,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchTable_IterateActiveEntriesIn_Lambda<Callback> {
    pub this_: *mut JSDispatchTable,
    pub callback: *mut Callback,
}

impl JSDispatchTable_IterateActiveEntriesIn_Lambda<MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5703> {
    #[inline]
    pub unsafe fn internal_call_u32_const_ebdce(this: *const Self, index: u32) {
        if !JSDispatchEntry::IsFreelistEntry(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*(*this).this_).base.base,
            index,
        )) {
            MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5703::call(
                (*this).callback,
                JSDispatchTable::IndexToHandle(index),
            );
        }
    }
}

impl JSDispatchTable_IterateActiveEntriesIn_Lambda<ReadOnlyPromotionImpl_UpdatePointers_Lambda> {
    #[inline]
    pub unsafe fn internal_call_u32_const_16c61(this: *const Self, index: u32) {
        if !JSDispatchEntry::IsFreelistEntry(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*(*this).this_).base.base,
            index,
        )) {
            ReadOnlyPromotionImpl_UpdatePointers_Lambda::call((*this).callback, JSDispatchTable::IndexToHandle(index));
        }
    }
}

impl JSDispatchTable {
    pub unsafe fn Sweep_Lambda(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
        counters: *mut Counters,
        callback: MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2934,
    ) -> u32 {
        let num_live_entries =
            ExternalEntityTable::<JSDispatchEntry, 536870912>::internal_GenericSweep_Lambda_Space_ptr_Lambda_297_1f8ab(
                this as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
                space,
                callback,
            );
        Histogram::AddSample(Counters::js_dispatch_table_entries_count(counters), num_live_entries as i32);
        num_live_entries
    }

    // LINT.IfChange(IsCompatibleCode)
    // static
    #[inline]
    pub unsafe fn IsCompatibleCode(code: internal_Tagged_c3d49<Code, Tagged_HeapObject>, parameter_count: u16) -> bool {
        if Code::entrypoint_tag(code.op_arrow()) != kJSEntrypointTag {
            // Target code doesn't use JS linkage. This cannot be valid.
            return false;
        }
        if Code::parameter_count(code.op_arrow()) == parameter_count {
            // Dispatch entry and code have the same signature. This is correct.
            return true;
        }
        // Signature mismatch. This is mostly not safe, except for certain varargs
        // builtins which are able to correctly handle such a mismatch. Examples
        // include builtins like the InterpreterEntryTrampoline or the JSToWasm
        // wrappers which determine their actual parameter count at runtime (see
        // CodeStubAssembler::EmitBuiltinProlog()), or internal builtins that end up
        // tailcalling into other code such as CompileLazy.
        //
        // Currently, we also allow this for testing code (from our test suites).
        // TODO(saelo): maybe we should also forbid this just to be sure.
        if Code::kind(code.op_arrow()) == code_kind::FOR_TESTING_JS {
            return true;
        }
        Builtins::IsJSTrampoline(Code::builtin_id(code.op_arrow()))
    }
}

impl JSDispatchEntry {
    pub unsafe fn CheckFieldOffsets() {}
}

impl JSDispatchTable {
    pub unsafe fn Verify(
        this: *mut Self,
        isolate: *mut Isolate,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
    ) {
        ExternalEntityTable::<JSDispatchEntry, 536870912>::internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_d6375(
            this as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            space,
            JSDispatchTable_Verify_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchTable_Verify_Lambda {
    pub this_: *mut JSDispatchTable,
}

impl JSDispatchTable_Verify_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32) {
        let entry = SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*(*this).this_).base.base, index);
        if JSDispatchEntry::IsFreelistEntry(entry) {
            return;
        }
        // 1. The object must be a valid Code object.
        let obj = Tagged_Object::new_usize(JSDispatchEntry::GetCodePointer(entry));
        rt::check!(Is_Code_Object(obj), V8_Fatal, c"Is<Code>(obj)");
        let code =
            internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<Code>(obj, SourceLocation::CurrentIfDebug());
        // 2. The code must be compatible with the entry's parameter count.
        let parameter_count = JSDispatchEntry::GetParameterCount(entry);
        rt::check!(
            JSDispatchTable::IsCompatibleCode(code, parameter_count),
            V8_Fatal,
            c"IsCompatibleCode(code, parameter_count)"
        );
    }
}

impl JSDispatchTable {
    pub unsafe fn PrintEntry(this: *mut Self, mut handle: StrongAlias<JSDispatchHandleAliasTag, u32>) {
        let index = Self::HandleToIndex(handle);
        PrintF(
            c"JSDispatchEntry (handle: %u) @ %p\n".as_ptr(),
            rt::va!(
                *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle),
                SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index)
            ),
        );
        PrintF(c"* code %p\n".as_ptr(), rt::va!(Self::GetCode(this, handle).base.address() as *mut rt::c_void));
        PrintF(
            c"* params %d\n".as_ptr(),
            rt::va!(JSDispatchEntry::GetParameterCount(SegmentedTable::<JSDispatchEntry, 536870912>::at(
                &raw mut (*this).base.base,
                Self::HandleToIndex(handle)
            )) as i32),
        );
        PrintF(c"* entrypoint %p\n".as_ptr(), rt::va!(Self::GetEntrypoint(this, handle) as *mut rt::c_void));
    }

    pub unsafe fn PrintCurrentTieringRequest(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        isolate: *mut Isolate,
        os: *mut ostream,
    ) {
        if Self::IsTieringRequested_TieringBuiltin(this, handle, tiering_builtin::kStartMaglevOptimizeJob, isolate) {
            op_shl_char_traits_i8_i8_ptr(os, c"StartMaglevOptimizeJob".as_ptr());
            return;
        }
        if Self::IsTieringRequested_TieringBuiltin(this, handle, tiering_builtin::kOptimizeMaglevEager, isolate) {
            op_shl_char_traits_i8_i8_ptr(os, c"OptimizeMaglevEager".as_ptr());
            return;
        }
        if Self::IsTieringRequested_TieringBuiltin(this, handle, tiering_builtin::kStartTurbofanOptimizeJob, isolate) {
            op_shl_char_traits_i8_i8_ptr(os, c"StartTurbofanOptimizeJob".as_ptr());
            return;
        }
        if Self::IsTieringRequested_TieringBuiltin(this, handle, tiering_builtin::kOptimizeTurbofanEager, isolate) {
            op_shl_char_traits_i8_i8_ptr(os, c"OptimizeTurbofanEager".as_ptr());
            return;
        }
        if Self::IsTieringRequested_TieringBuiltin(this, handle, tiering_builtin::kFunctionLogNextExecution, isolate) {
            op_shl_char_traits_i8_i8_ptr(os, c"FunctionLogNextExecution".as_ptr());
            return;
        }
        if Self::IsTieringRequested_TieringBuiltin(
            this,
            handle,
            tiering_builtin::kMarkReoptimizeLazyDeoptimized,
            isolate,
        ) {
            op_shl_char_traits_i8_i8_ptr(os, c"MarkReoptimizeLazyDeoptimized".as_ptr());
            return;
        }
        if Self::IsTieringRequested_TieringBuiltin(this, handle, tiering_builtin::kMarkLazyDeoptimized, isolate) {
            op_shl_char_traits_i8_i8_ptr(os, c"MarkLazyDeoptimized".as_ptr());
            return;
        }
        if Self::IsTieringRequested_TieringBuiltin(this, handle, tiering_builtin::kMarkFlushed, isolate) {
            op_shl_char_traits_i8_i8_ptr(os, c"MarkFlushed".as_ptr());
        }
    }
}

// *
// The entries of a JSDispatchTable.
//
// An entry contains all information to call a JavaScript function in a
// sandbox-compatible way: the entrypoint and the parameter count (~= the
// signature of the function). The entrypoint will always point to the current
// code of the function, thereby enabling seamless tiering.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchEntry {
    // The first word contains the pointer to the (executable) entrypoint.
    pub entrypoint_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub code_object_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub encoded_word_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub padding_: usize,
}

impl JSDispatchEntry {
    // We write-protect the JSDispatchTable on platforms that support it for
    // forward-edge CFI.
    pub const IsWriteProtected: bool = true;

    // Constants for access from generated code.
    // These are static_assert'ed to be correct in CheckFieldOffsets().
    pub const kEntrypointOffset: usize = 0;

    pub const kCodeObjectOffset: usize = kSystemPointerSize as usize;

    pub const kObjectPointerOffset: usize = 0;

    pub const kMaxParameterCountBits: u32 = 16;

    pub const kParameterCountMask: u32 = ((1i32 << Self::kMaxParameterCountBits) - 1) as u32;

    // On x64, only the top byte is set so that it does not overlap with 57-bit
    // user-space addresses (LA57).
    pub const kFreeEntryTag: usize = 0xff00000000000000;

    pub const kParameterCountOffset: usize = (2 * kSystemPointerSize) as usize;

    pub const kObjectPointerShift: u32 = 0;

    pub const kTagAndMarkBitMask: usize = Self::kFreeEntryTag;

    pub const kMarkingBit: usize = (1i32 << Self::kMaxParameterCountBits) as usize;
}

// *
// JSDispatchTable.
//
// The JSDispatchTable achieves two central goals:
//
// 1. It provides fine-grained forward-edge CFI for JavaScript function calls.
// Both in the context of the V8 Sandbox and for process-wide CFI. For the
// sandbox, this requires keeping the table outside of the sandbox and storing
// both the function's entrypoints and its parameter count in it. That way, it
// is guaranteed that every JSFunction call (1) lands at a valid JavaScript
// entrypoint, and (2) uses the correct signature (~= parameter count). For
// process-wide CFI, this table is write-protected using for example Intel
// PKEYs. That way, even an attacker with an arbitrary, process-wide write
// primitive cannot execute arbitrary code via JavaScript functions.
//
// 2. It enables cheap and fast tiering. When the JSDispatchTable is used, a
// group of related JSFunctions (roughly those sharing the same SFI) share one
// table entry. When the functions should tier up or down, only the entry needs
// to be updated to point to the new code. Without such a table, every function
// entrypoint would need to check if it needs to tier up or down, thereby
// incurring some overhead on every function invocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchTable {
    pub base: ExternalEntityTable<JSDispatchEntry, 536870912>,
}

impl JSDispatchTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ExternalEntityTable::<JSDispatchEntry, 536870912>::new() } }

    #[inline]
    pub unsafe fn GetStaticHandleForReadOnlySegmentEntry(index: i32) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        Self::IndexToHandle((kInternalNullEntryIndex + 1).wrapping_add(index as u32))
    }

    // The base address of this table, for use in JIT compilers.
    #[inline]
    pub unsafe fn base_address(this: *const Self) -> usize {
        SegmentedTableBase::base(&raw const (*this).base.base.base)
    }

    #[inline]
    pub unsafe fn HandleToIndex(mut handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> u32 {
        let index = (*StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle))
            .wrapping_shr(kJSDispatchHandleShift);
        index
    }

    #[inline]
    pub unsafe fn IndexToHandle(index: u32) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        let handle =
            StrongAlias::<JSDispatchHandleAliasTag, u32>::base_new_T_68e01(index.wrapping_shl(kJSDispatchHandleShift));
        handle
    }
}
