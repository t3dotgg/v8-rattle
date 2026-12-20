// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/js-dispatch-table-inl.h, src/sandbox/js-dispatch-table.cc, src/sandbox/js-dispatch-table.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::{Internals, kHeapObjectTag, kNullAddress};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_usize};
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
use crate::src::common::globals::{kJSDispatchHandleShift, kJSDispatchTableEntrySize, kSystemPointerSize};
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
use rt::offset_of;

impl JSDispatchEntry {
    // Include the non-inl header before the rest of the headers.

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
        // Updates to code_object_/encoded_word_ must use release stores (paired with
        // acquire loads in GetCodePointer()) so that background threads (such as
        // concurrent marking) that read the Code pointer do not observe an
        // uninitialized Code object on the heap.
        //
        // In addition, the parameter count (in encoded_word_ on 64-bit, or
        // parameter_count_ on 32-bit) must be written before the release store to
        // entrypoint_ (on 64-bit) / next_free_entry_ (on 32-bit) transitions the
        // entry out of the freelist state. Because that final store uses release
        // ordering (paired with the acquire load in
        // IsFreelistOrUninitializedEntry()), preceding stores to the parameter count
        // (even when relaxed) cannot be reordered past it, preventing concurrent
        // readers in GetParameterCount() from observing a non-free entry with a stale
        // parameter count.

        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*this).encoded_word_.base.base,
            payload,
            memory_order_relaxed,
        );
        <__Cr___atomic_base_65f19<usize>>::store(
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
        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*this).entrypoint_.base.base,
            entrypoint,
            memory_order_release,
        );
    }

    #[inline]
    pub unsafe fn GetEntrypoint(this: *const Self) -> usize {
        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).entrypoint_.base.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn GetCodePointer(this: *const Self) -> usize {
        // Use acquire loads (paired with release stores in MakeJSDispatchEntry() and
        // SetCodeAndEntrypointPointer()) to ensure the target Code object's fields on
        // the heap are visible before dereferencing the returned pointer.

        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).code_object_.base.base,
            memory_order_acquire,
        )
    }

    #[inline]
    pub unsafe fn GetCode(this: *const Self) -> internal_Tagged_c3d49<Code> {
        internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<Code>(
            Tagged_Object::new_usize(Self::GetCodePointer(this)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetParameterCount(this: *const Self) -> u16 {
        // Loading a pointer out of a freed or uninitialized entry will always result
        // in an invalid pointer (e.g. upper bits set or nullptr). However, here we're
        // just loading an integer (the parameter count), so we must ensure that we're
        // not getting that from a freed or uninitialized (zero-filled) entry.
        rt::check!(!Self::IsFreelistOrUninitializedEntry(this), V8_Fatal, c"!IsFreelistOrUninitializedEntry()");
        const { assert!(Self::kParameterCountMask != 0) };
        let payload = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).encoded_word_.base.base,
            memory_order_relaxed,
        );
        (payload & Self::kParameterCountMask as usize) as u16
    }
}

impl JSDispatchTable {
    /// Retrieves the Code stored in the entry referenced by the given handle.
    ///
    /// TODO(saelo): in the future, we might store either a Code or a
    /// BytecodeArray in the entries. At that point, this could be changed to
    /// return a Tagged<Union<Code, BytecodeArray>>.
    #[inline]
    pub unsafe fn GetCode(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
    ) -> internal_Tagged_c3d49<Code> {
        let index = Self::HandleToIndex(handle);
        JSDispatchEntry::GetCode(SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index))
    }

    /// NB: Callee must use WriteBarrier::ForJSDispatchHandle or similar.
    #[inline]
    pub unsafe fn SetCodeNoWriteBarrier(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        new_code: internal_Tagged_c3d49<Code>,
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

    /// Updates the entry referenced by the given handle to the given Code and its
    /// entrypoint. The code must be compatible with the specified entry. In
    /// particular, the two must use the same parameter count.
    #[inline]
    pub unsafe fn SetCode(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        new_code: internal_Tagged_c3d49<Code>,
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
        new_code: internal_Tagged_c3d49<Code>,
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
        new_code: internal_Tagged_c3d49<Code>,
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
        new_code: internal_Tagged_c3d49<Code>,
        new_entrypoint: usize,
        isolate: *mut Isolate,
    ) {
        rt::check!(
            Self::IsCompatibleCode(new_code, Self::GetParameterCount(this, handle)),
            V8_Fatal,
            c"IsCompatibleCode(new_code, GetParameterCount(handle))"
        );
        // The object should be in old space to avoid creating old-to-new references.
        let index = Self::HandleToIndex(handle);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".as_ptr()));
        JSDispatchEntry::SetCodeAndEntrypointPointer(
            SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index),
            new_code.base.base.ptr(),
            new_entrypoint,
            isolate,
        );
    }

    /// Execute a tiering builtin instead of the actual code. Leaves the Code
    /// pointer untouched and changes only the entrypoint.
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

    /// Check if and/or which tiering builtin is installed.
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

    /// Resets the entrypoint to the code's entrypoint.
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

    /// Allocates a new entry in the table and initialize it.
    ///
    /// Note: If possible allocate dispatch handles through the factory.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn AllocateAndInitializeEntry(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
        parameter_count: u16,
        new_code: internal_Tagged_c3d49<Code>,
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
        new_code: internal_Tagged_c3d49<Code>,
    ) -> optional_JSDispatchHandle {
        // Disabled builtins should be replaced with the kIllegal by the caller.
        // This DCHECK is just for convenience, next SBXCHECK(IsCompatibleCode())
        // will catch disabled builtins anyway.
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
        // Updates to code_object_/encoded_word_ must use release stores (paired with
        // acquire loads in GetCodePointer()) so that background threads that read the
        // new Code pointer do not observe an uninitialized Code object on the heap.

        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*this).entrypoint_.base.base,
            new_entrypoint,
            memory_order_relaxed,
        );
        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*this).code_object_.base.base,
            new_object,
            memory_order_release,
        );
    }

    #[inline]
    pub unsafe fn SetEntrypointPointer(this: *mut Self, new_entrypoint: usize) {
        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*this).entrypoint_.base.base,
            new_entrypoint,
            memory_order_relaxed,
        );
    }

    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn MakeFreelistEntry(this: *mut Self, next_entry_index: u32) {
        let payload = Self::kFreeEntryTag | next_entry_index as usize;
        <__Cr___atomic_base_65f19<usize>>::store(&raw mut (*this).entrypoint_.base.base, payload, memory_order_release);
        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*this).code_object_.base.base,
            kNullAddress,
            memory_order_relaxed,
        );
        <__Cr___atomic_base_65f19<usize>>::store(
            &raw mut (*this).encoded_word_.base.base,
            Self::kParameterCountMask as usize,
            memory_order_relaxed,
        );
    }

    /// Helper to check if an entry is a freelist entry using an already-loaded
    /// entrypoint value.
    #[inline]
    pub unsafe fn IsFreelistEntry_usize(this: *const Self, entrypoint: usize) -> bool {
        (entrypoint & Self::kFreeEntryTag) == Self::kFreeEntryTag
    }

    /// Returns true if this entry is a freelist entry.
    #[inline]
    pub unsafe fn IsFreelistEntry(this: *const Self) -> bool {
        let entrypoint = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).entrypoint_.base.base,
            memory_order_acquire,
        );
        Self::IsFreelistEntry_usize(this, entrypoint)
    }

    /// Returns true if this entry is a freelist entry or an uninitialized
    /// (zero-filled) entry.
    #[inline]
    pub unsafe fn IsFreelistOrUninitializedEntry(this: *const Self) -> bool {
        let entrypoint = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).entrypoint_.base.base,
            memory_order_acquire,
        );
        entrypoint == kNullAddress || Self::IsFreelistEntry_usize(this, entrypoint)
    }

    /// Get the index of the next entry on the freelist. This method may be
    /// called even when the entry is not a freelist entry. However, the result
    /// is only valid if this is a freelist entry. This behaviour is required
    /// for efficient entry allocation, see TryAllocateEntryFromFreelist.
    #[inline]
    pub unsafe fn GetNextFreelistEntryIndex(this: *const Self) -> __Cr_optional_15d95<u32> {
        let entrypoint = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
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

    /// Mark this entry as alive during garbage collection.
    #[inline]
    pub unsafe fn Mark(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_or_usize(
            &raw mut (*this).encoded_word_.base,
            Self::kMarkingBit,
            memory_order_relaxed,
        );
    }

    /// Unmark this entry during sweeping.
    #[inline]
    pub unsafe fn Unmark(this: *mut Self) {
        let mut value = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).encoded_word_.base.base,
            memory_order_relaxed,
        );
        value &= !Self::kMarkingBit;
        <__Cr___atomic_base_65f19<usize>>::store(&raw mut (*this).encoded_word_.base.base, value, memory_order_relaxed);
    }

    /// Test whether this entry is currently marked as alive.
    #[inline]
    pub unsafe fn IsMarked(this: *const Self) -> bool {
        let value = <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).encoded_word_.base.base,
            memory_order_relaxed,
        );
        (value & Self::kMarkingBit) != 0
    }
}

impl JSDispatchTable {
    /// Retrieves the entrypoint of the entry referenced by the given handle.
    #[inline]
    pub unsafe fn GetEntrypoint(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> usize {
        let index = Self::HandleToIndex(handle);
        JSDispatchEntry::GetEntrypoint(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ))
    }

    /// Returns the address of the Code object stored in the specified entry.
    #[inline]
    pub unsafe fn GetCodeAddress(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> usize {
        let index = Self::HandleToIndex(handle);
        let ptr = JSDispatchEntry::GetCodePointer(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ));
        ptr
    }

    /// Retrieves the parameter count of the entry referenced by the given handle.
    #[inline]
    pub unsafe fn GetParameterCount(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> u16 {
        let index = Self::HandleToIndex(handle);
        JSDispatchEntry::GetParameterCount(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ))
    }

    /// Marks the specified entry as alive.
    ///
    /// This method is atomic and can be called from background threads.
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

    /// Iterate over all active entries in the given space.
    ///
    /// The callback function will be invoked once for every entry that is
    /// currently in use, i.e. has been allocated and not yet freed, and will
    /// receive the handle of that entry.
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
    /// Frees all unmarked entries in the given space.
    ///
    /// This method must only be called while mutator threads are stopped as it is
    /// not safe to allocate table entries while a space is being swept.
    ///
    /// Returns the number of live entries after sweeping.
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

    /// LINT.IfChange(IsCompatibleCode)
    /// static
    #[inline]
    pub unsafe fn IsCompatibleCode(code: internal_Tagged_c3d49<Code>, parameter_count: u16) -> bool {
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
    pub unsafe fn CheckFieldOffsets() {
        const { assert!(Self::kEntrypointOffset == offset_of!(Self, entrypoint_)) };
        const { assert!(Self::kCodeObjectOffset == offset_of!(Self, code_object_)) };
        const { assert!(Self::kParameterCountOffset == offset_of!(Self, encoded_word_)) };
        const { assert!(Self::kParameterCountMask == 0xffff) };
    }
}

impl JSDispatchTable {
    /// Verifies that all entries in the given space are valid.
    ///
    /// In practice, this means that every active entry must point to a valid
    /// (e.g. not freed or corrupted) object of the expected type. As a general
    /// rule, the table must be in a consistent state (and so pass verification)
    /// whenever we can execute JS or Wasm code.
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

/// *
/// The entries of a JSDispatchTable.
///
/// An entry contains all information to call a JavaScript function in a
/// sandbox-compatible way: the entrypoint and the parameter count (~= the
/// signature of the function). The entrypoint will always point to the current
/// code of the function, thereby enabling seamless tiering.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchEntry {
    /// The first word contains the pointer to the (executable) entrypoint.
    pub entrypoint_: atomic_usize,
    // On x64, the entry is 32 bytes to support full 57-bit (LA57) pointers.
    // Following the entrypoint word, the second word contains the tagged Code
    // object pointer, the third word contains the marking bit and 16-bit
    // parameter count, and the fourth word is unused padding:
    //
    // +----------------------------------------------------------+
    // | Bits 63 ... 0                                            |
    // |  HeapObject pointer                                      |
    // +----------------------+---------------+-------------------+
    // | Bits 63 ... 17       | Bit 16        | Bits 15 ... 0     |
    // |  Unused              |  Marking bit  |  Parameter count  |
    // +----------------------+---------------+-------------------+
    // | Bits 63 ... 0                                            |
    // |  Padding (unused)                                        |
    // +----------------------------------------------------------+
    //
    // On the other 64 bit architectures the second word of the entry contains (1)
    // the pointer to the code object associated with this entry, (2) the marking
    // bit of the entry in the LSB of the object pointer (which must be unused as
    // the address must be aligned), and (3) the 16-bit parameter count. The
    // parameter count is stored in the lower 16 bits and therefore the pointer is
    // shifted to the left. The final format therefore looks as follows:
    //
    // +----------------------+---------------+-------------------+
    // | Bits 63 ... 17       | Bit 16        | Bits 15 ... 0     |
    // |  HeapObject pointer  |  Marking bit  |  Parameter count  |
    // +----------------------+---------------+-------------------+
    //
    // On 32 bit architectures only the mark bit is shared with the pointer.
    //
    // +----------------------+---------------+
    // | Bits 32 ... 1        | Bit 0         |
    // |  HeapObject pointer  |  Marking bit  |
    // +----------------------+---------------+
    //
    // TODO(olivf): Find a better format that allows us to write atomically to the
    // individual parts and unify with 32 bit. For instance we could try to store
    // the code pointer in some compressd format, such that it fits into 32 bits.
    pub code_object_: atomic_usize,
    pub encoded_word_: atomic_usize,
    pub padding_: usize,
}

impl JSDispatchEntry {
    /// We write-protect the JSDispatchTable on platforms that support it for
    /// forward-edge CFI.
    pub const IsWriteProtected: bool = true;

    /// Constants for access from generated code.
    /// These are static_assert'ed to be correct in CheckFieldOffsets().
    pub const kEntrypointOffset: usize = 0;

    pub const kCodeObjectOffset: usize = kSystemPointerSize as usize;

    pub const kObjectPointerOffset: usize = 0;

    pub const kMaxParameterCountBits: u32 = 16;

    pub const kParameterCountMask: u32 = ((1i32 << Self::kMaxParameterCountBits) - 1) as u32;

    // Freelist entries contain the index of the next free entry in their lower 32
    // bits and are tagged with this tag.

    /// On x64, only the top byte is set so that it does not overlap with 57-bit
    /// user-space addresses (LA57).
    pub const kFreeEntryTag: usize = 0xff00000000000000;

    pub const kParameterCountOffset: usize = (2 * kSystemPointerSize) as usize;

    pub const kObjectPointerShift: u32 = 0;

    pub const kTagAndMarkBitMask: usize = Self::kFreeEntryTag;

    pub const kMarkingBit: usize = (1i32 << Self::kMaxParameterCountBits) as usize;
}

const _: () = assert!(size_of::<JSDispatchEntry>() == kJSDispatchTableEntrySize as usize);

/// *
/// JSDispatchTable.
///
/// The JSDispatchTable achieves two central goals:
///
/// 1. It provides fine-grained forward-edge CFI for JavaScript function calls.
/// Both in the context of the V8 Sandbox and for process-wide CFI. For the
/// sandbox, this requires keeping the table outside of the sandbox and storing
/// both the function's entrypoints and its parameter count in it. That way, it
/// is guaranteed that every JSFunction call (1) lands at a valid JavaScript
/// entrypoint, and (2) uses the correct signature (~= parameter count). For
/// process-wide CFI, this table is write-protected using for example Intel
/// PKEYs. That way, even an attacker with an arbitrary, process-wide write
/// primitive cannot execute arbitrary code via JavaScript functions.
///
/// 2. It enables cheap and fast tiering. When the JSDispatchTable is used, a
/// group of related JSFunctions (roughly those sharing the same SFI) share one
/// table entry. When the functions should tier up or down, only the entry needs
/// to be updated to point to the new code. Without such a table, every function
/// entrypoint would need to check if it needs to tier up or down, thereby
/// incurring some overhead on every function invocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchTable {
    pub base: ExternalEntityTable<JSDispatchEntry, 536870912>,
}
// Using `ExternalReferenceAsOperand(IsolateFieldId::kJSDispatchTable)` in the
// macro assembler to get the table's base address relies the offset being 0.
const _: () = assert!(Internals::kExternalEntityTableBasePointerOffset == 0);

impl JSDispatchTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ExternalEntityTable::<JSDispatchEntry, 536870912>::new() } }

    // Can be used to statically predict the handles if the pre allocated entries
    // are in the overall first read only segment of the whole table.

    #[inline]
    pub unsafe fn GetStaticHandleForReadOnlySegmentEntry(index: i32) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        Self::IndexToHandle((kInternalNullEntryIndex + 1).wrapping_add(index as u32))
    }

    /// The base address of this table, for use in JIT compilers.
    #[inline]
    pub unsafe fn base_address(this: *const Self) -> usize {
        SegmentedTableBase::base(&raw const (*this).base.base.base)
    }

    #[inline]
    pub unsafe fn HandleToIndex(mut handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> u32 {
        let index =
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_bcff7(&raw mut handle) >> kJSDispatchHandleShift;
        index
    }

    #[inline]
    pub unsafe fn IndexToHandle(index: u32) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        let handle = StrongAlias::<JSDispatchHandleAliasTag, u32>::base_new_T_68e01(index << kJSDispatchHandleShift);
        handle
    }
}
