// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/js-dispatch-table-inl.h, src/sandbox/js-dispatch-table.cc, src/sandbox/js-dispatch-table.h

use crate::include::v8_internal::{HEAP_OBJECT_TAG, Internals, NULL_ADDRESS};
use crate::lib::atomic::{MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base, atomic};
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string_view::string_view;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::synchronization_point_support::synchronization_point_test_only;
use crate::src::builtins::builtins::{Builtins, TieringBuiltin, tiering_builtin};
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{
    JS_DISPATCH_HANDLE_SHIFT, JS_DISPATCH_TABLE_ENTRY_SIZE, JS_DISPATCH_TABLE_ENTRY_SIZE_LOG2, SYSTEM_POINTER_SIZE,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::logging::counters::Counters;
use crate::src::objects::casting::{CastTraitsImpl, is, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::objects::{CastTraitsCode, Object, WriteBarrierMode};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::code_entrypoint_tag::JS_ENTRYPOINT_TAG;
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTableSpace, INTERNAL_NULL_ENTRY_INDEX};
use crate::src::sandbox::segmented_table::SegmentedTable;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAX_JS_DISPATCH_ENTRIES, src::heap::heap_layout::HeapLayout};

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
    pub entrypoint: atomic<usize, __atomic_base<usize>>,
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
    pub code_object: atomic<usize, __atomic_base<usize>>,
    pub encoded_word: atomic<usize, __atomic_base<usize>>,
    pub padding: usize,
}

impl JSDispatchEntry {
    /// We write-protect the JSDispatchTable on platforms that support it for
    /// forward-edge CFI.
    pub const IS_WRITE_PROTECTED: bool = true;

    /// Constants for access from generated code.
    /// These are static_assert'ed to be correct in check_field_offsets().
    pub const ENTRYPOINT_OFFSET: usize = 0;

    pub const CODE_OBJECT_OFFSET: usize = SYSTEM_POINTER_SIZE as usize;

    pub const OBJECT_POINTER_OFFSET: usize = 0;

    pub const MAX_PARAMETER_COUNT_BITS: u32 = 16;

    pub const PARAMETER_COUNT_MASK: u32 = ((1i32 << Self::MAX_PARAMETER_COUNT_BITS) - 1) as u32;

    // Freelist entries contain the index of the next free entry in their lower 32
    // bits and are tagged with this tag.

    /// On x64, only the top byte is set so that it does not overlap with 57-bit
    /// user-space addresses (LA57).
    pub const FREE_ENTRY_TAG: usize = 0xff00000000000000;

    pub const PARAMETER_COUNT_OFFSET: usize = (2 * SYSTEM_POINTER_SIZE) as usize;

    pub const OBJECT_POINTER_SHIFT: u32 = 0;

    pub const TAG_AND_MARK_BIT_MASK: usize = Self::FREE_ENTRY_TAG;

    pub const MARKING_BIT: usize = (1i32 << Self::MAX_PARAMETER_COUNT_BITS) as usize;
}

const _: () = assert!(size_of::<JSDispatchEntry>() == JS_DISPATCH_TABLE_ENTRY_SIZE as usize);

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

rt::derives!(JSDispatchTable, base: ExternalEntityTable<JSDispatchEntry, 536870912>);
// Using `external_reference_as_operand(IsolateFieldId::JSDispatchTable)` in the
// macro assembler to get the table's base address relies the offset being 0.
const _: () = assert!(Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET == 0);

impl JSDispatchTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ExternalEntityTable::new() } }

    // Can be used to statically predict the handles if the pre allocated entries
    // are in the overall first read only segment of the whole table.

    #[inline]
    pub unsafe fn get_static_handle_for_read_only_segment_entry(index: i32) -> JSDispatchHandle {
        Self::index_to_handle((INTERNAL_NULL_ENTRY_INDEX + 1).wrapping_add(index as u32))
    }

    #[inline]
    pub unsafe fn offset_of_entry(handle: JSDispatchHandle) -> i32 {
        (Self::handle_to_index(handle) << JS_DISPATCH_TABLE_ENTRY_SIZE_LOG2) as i32
    }

    /// The base address of this table, for use in JIT compilers.
    #[inline]
    pub unsafe fn base_address(&self) -> usize { self.base() }

    #[inline]
    pub unsafe fn handle_to_index(handle: JSDispatchHandle) -> u32 {
        let index = *handle.value_mut() >> JS_DISPATCH_HANDLE_SHIFT;
        // DCHECK_EQ(handle.value(), index << JS_DISPATCH_HANDLE_SHIFT);
        index
    }

    #[inline]
    pub unsafe fn index_to_handle(index: u32) -> JSDispatchHandle {
        let handle = JSDispatchHandle::new(index << JS_DISPATCH_HANDLE_SHIFT);
        // DCHECK_EQ(index, handle.value() >> JS_DISPATCH_HANDLE_SHIFT);
        handle
    }
}

impl JSDispatchEntry {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn make_js_dispatch_entry(
        &self,
        object: usize,
        entrypoint: usize,
        parameter_count: u16,
        mark_as_alive: bool,
    ) {
        rt::dcheck!(self.is_freelist_or_uninitialized_entry());
        rt::dcheck!(entrypoint != NULL_ADDRESS);
        rt::dcheck!((object & HEAP_OBJECT_TAG as usize) == 0);
        rt::dcheck!((parameter_count as u32 & !Self::PARAMETER_COUNT_MASK) == 0);
        let mut payload = parameter_count as usize;
        rt::dcheck!((payload & Self::MARKING_BIT) == 0);
        if mark_as_alive {
            payload |= Self::MARKING_BIT;
        }
        // Updates to code_object_/encoded_word_ must use release stores (paired with
        // acquire loads in get_code_pointer()) so that background threads (such as
        // concurrent marking) that read the Code pointer do not observe an
        // uninitialized Code object on the heap.
        //
        // In addition, the parameter count (in encoded_word on 64-bit, or
        // parameter_count on 32-bit) must be written before the release store to
        // entrypoint (on 64-bit) / next_free_entry (on 32-bit) transitions the
        // entry out of the freelist state. Because that final store uses release
        // ordering (paired with the acquire load in
        // is_freelist_or_uninitialized_entry()), preceding stores to the parameter count
        // (even when relaxed) cannot be reordered past it, preventing concurrent
        // readers in GetParameterCount() from observing a non-free entry with a stale
        // parameter count.

        self.encoded_word.store(payload, MEMORY_ORDER_RELAXED);
        self.code_object.store(object | HEAP_OBJECT_TAG as usize, MEMORY_ORDER_RELEASE);
        synchronization_point_test_only!(string_view::of(c"JSDispatchEntryMake"));
        self.entrypoint.store(entrypoint, MEMORY_ORDER_RELEASE);
        rt::dcheck!(!self.is_freelist_or_uninitialized_entry());
    }

    #[inline]
    // DCHECK(!is_freelist_or_uninitialized_entry());
    pub unsafe fn get_entrypoint(&self) -> usize { self.entrypoint.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn get_code_pointer(&self) -> usize {
        rt::dcheck!(!self.is_freelist_or_uninitialized_entry());
        // Use acquire loads (paired with release stores in make_js_dispatch_entry() and
        // set_code_and_entrypoint_pointer()) to ensure the target Code object's fields on
        // the heap are visible before dereferencing the returned pointer.

        self.code_object.load(MEMORY_ORDER_ACQUIRE)
    }

    #[inline]
    pub unsafe fn get_code(&self) -> Tagged<Code> {
        trusted_cast::<Code, Object, _, _>(TaggedObject::with_usize(self.get_code_pointer()))
    }

    #[inline]
    pub unsafe fn get_parameter_count(&self) -> u16 {
        // Loading a pointer out of a freed or uninitialized entry will always result
        // in an invalid pointer (e.g. upper bits set or nullptr). However, here we're
        // just loading an integer (the parameter count), so we must ensure that we're
        // not getting that from a freed or uninitialized (zero-filled) entry.
        check!(!self.is_freelist_or_uninitialized_entry(), c"!IsFreelistOrUninitializedEntry()");
        const { assert!(Self::PARAMETER_COUNT_MASK != 0) };
        let payload = self.encoded_word.load(MEMORY_ORDER_RELAXED);
        (payload & Self::PARAMETER_COUNT_MASK as usize) as u16
    }
}

impl JSDispatchTable {
    /// Retrieves the Code stored in the entry referenced by the given handle.
    ///
    /// TODO(saelo): in the future, we might store either a Code or a
    /// BytecodeArray in the entries. At that point, this could be changed to
    /// return a Tagged<Union<Code, BytecodeArray>>.
    #[inline]
    pub unsafe fn get_code(&self, handle: JSDispatchHandle) -> Tagged<Code> {
        let index = Self::handle_to_index(handle);
        self.at_mut(index).get_code()
    }

    /// NB: Callee must use WriteBarrier::for_js_dispatch_handle or similar.
    #[inline]
    pub unsafe fn set_code_no_write_barrier(
        &self,
        handle: JSDispatchHandle,
        new_code: Tagged<Code>,
        isolate: Ptr<Isolate>,
    ) {
        self.set_code_and_entrypoint_no_write_barrier(handle, new_code, new_code.instruction_start(), isolate);
    }

    /// Updates the entry referenced by the given handle to the given Code and its
    /// entrypoint. The code must be compatible with the specified entry. In
    /// particular, the two must use the same parameter count.
    #[inline]
    pub unsafe fn set_code(
        &self,
        handle: JSDispatchHandle,
        new_code: Tagged<Code>,
        host: TaggedHeapObject,
        isolate: Ptr<Isolate>,
        mode: WriteBarrierMode,
    ) {
        self.set_code_no_write_barrier(handle, new_code, isolate);
        WriteBarrier::for_js_dispatch_handle(host, handle, mode);
    }

    #[inline]
    pub unsafe fn set_code_keep_tiering_request_no_write_barrier(
        &self,
        handle: JSDispatchHandle,
        new_code: Tagged<Code>,
        isolate: Ptr<Isolate>,
    ) {
        if self.is_tiering_requested(handle) {
            self.set_code_and_entrypoint_no_write_barrier(handle, new_code, self.get_entrypoint(handle), isolate);
        } else {
            self.set_code_and_entrypoint_no_write_barrier(handle, new_code, new_code.instruction_start(), isolate);
        }
    }

    #[inline]
    pub unsafe fn set_code_keep_tiering_request(
        &self,
        handle: JSDispatchHandle,
        new_code: Tagged<Code>,
        host: TaggedHeapObject,
        isolate: Ptr<Isolate>,
        mode: WriteBarrierMode,
    ) {
        self.set_code_keep_tiering_request_no_write_barrier(handle, new_code, isolate);
        WriteBarrier::for_js_dispatch_handle(host, handle, mode);
    }

    #[inline]
    pub unsafe fn set_code_and_entrypoint_no_write_barrier(
        &self,
        handle: JSDispatchHandle,
        new_code: Tagged<Code>,
        new_entrypoint: usize,
        isolate: Ptr<Isolate>,
    ) {
        rt::dcheck!(new_entrypoint != NULL_ADDRESS);
        sbxcheck!(
            Self::is_compatible_code(new_code, self.get_parameter_count(handle)),
            c"IsCompatibleCode(new_code, GetParameterCount(handle))"
        );
        // The object should be in old space to avoid creating old-to-new references.
        rt::dcheck!(!HeapLayout::in_young_generation_heap_object(new_code.base));
        let index = Self::handle_to_index(handle);
        rt::dcheck!(index >= ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX);
        // A new closure mostly brings the code that the entry has already. To look is
        // much cheaper than to make the table writable. (Not with get_code(): during a
        // compaction the entry's old Code object may have moved away.)
        if self.at_mut(index).get_code_pointer() == new_code.base.base.ptr()
            && self.at_mut(index).get_entrypoint() == new_entrypoint
        {
            return;
        }
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".p()));
        self.at_mut(index).set_code_and_entrypoint_pointer(new_code.base.base.ptr(), new_entrypoint, isolate);
    }

    /// Execute a tiering builtin instead of the actual code. Leaves the Code
    /// pointer untouched and changes only the entrypoint.
    #[inline]
    pub unsafe fn set_tiering_request(&self, handle: JSDispatchHandle, builtin: TieringBuiltin, isolate: Ptr<Isolate>) {
        // DCHECK(IsValidTieringBuiltin(builtin));
        let index = Self::handle_to_index(handle);
        rt::dcheck!(index >= ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".p()));
        self.at_mut(index).set_entrypoint_pointer(*isolate.builtin_entry_table().offset(builtin as u32 as isize));
    }

    /// Check if and/or which tiering builtin is installed.
    #[inline]
    pub unsafe fn is_tiering_requested(&self, handle: JSDispatchHandle) -> bool {
        let index = Self::handle_to_index(handle);
        rt::dcheck!(index >= ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX);
        let entrypoint = self.at_mut(index).get_entrypoint();
        let code_entrypoint = self.at_mut(index).get_code().instruction_start();
        code_entrypoint != entrypoint
    }

    #[inline]
    pub unsafe fn is_tiering_requested_with_builtin(
        &self,
        handle: JSDispatchHandle,
        builtin: TieringBuiltin,
        isolate: Ptr<Isolate>,
    ) -> bool {
        let index = Self::handle_to_index(handle);
        rt::dcheck!(index >= ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX);
        let entrypoint = self.at_mut(index).get_entrypoint();
        let code_entrypoint = self.at_mut(index).get_code().instruction_start();
        if entrypoint == code_entrypoint {
            return false;
        }
        entrypoint == EmbeddedData::from_blob_with_isolate(isolate).instruction_start_of(builtin)
    }

    /// Resets the entrypoint to the code's entrypoint.
    #[inline]
    pub unsafe fn reset_tiering_request(&self, handle: JSDispatchHandle) {
        if !self.is_tiering_requested(handle) {
            return;
        }
        let index = Self::handle_to_index(handle);
        rt::dcheck!(index >= ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".p()));
        self.at_mut(index).set_entrypoint_pointer(self.at_mut(index).get_code().instruction_start());
    }

    /// Allocates a new entry in the table and initialize it.
    ///
    /// Note: If possible allocate dispatch handles through the factory.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn allocate_and_initialize_entry(
        &self,
        space: Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>>,
        parameter_count: u16,
        new_code: Tagged<Code>,
    ) -> JSDispatchHandle {
        let res = self.try_allocate_and_initialize_entry(space, parameter_count, new_code);
        if res.to_bool() {
            return *res.deref_mut_2();
        }
        V8::fatal_process_out_of_memory(
            Ptr::null(),
            c"JSDispatchTable::AllocateAndInitializeEntry".p(),
            NO_OOM_DETAILS.p(),
        )
    }

    #[inline]
    pub unsafe fn try_allocate_and_initialize_entry(
        &self,
        space: Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>>,
        parameter_count: u16,
        new_code: Tagged<Code>,
    ) -> optional_3<JSDispatchHandle> {
        // DCHECK(space->BelongsTo(this));
        // Disabled builtins should be replaced with the Illegal by the caller.
        // This DCHECK is just for convenience, next SBXCHECK(is_compatible_code())
        // will catch disabled builtins anyway.
        // DCHECK(!new_code->is_disabled_builtin());
        // DCHECK_NE(new_code->instruction_start(), NULL_ADDRESS);
        sbxcheck!(Self::is_compatible_code(new_code, parameter_count), c"IsCompatibleCode(new_code, parameter_count)");
        let maybe_index = self.try_allocate_entry::<{ SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX }, { ExternalEntityTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT }>(space);
        let index: u32 = if maybe_index.to_bool() { *maybe_index.deref_mut() } else { return optional_3::new() };
        let entry = self.at_mut(index);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable initialize".p()));
        entry.make_js_dispatch_entry(
            new_code.base.address(),
            new_code.instruction_start(),
            parameter_count,
            space.allocate_black(),
        );
        optional_3::from_value(Self::index_to_handle(index))
    }
}

impl JSDispatchEntry {
    #[inline]
    pub unsafe fn set_code_and_entrypoint_pointer(
        &self,
        new_object: usize,
        new_entrypoint: usize,
        isolate: Ptr<Isolate>,
    ) {
        rt::dcheck!(new_entrypoint != NULL_ADDRESS);
        // Updates to code_object_/encoded_word_ must use release stores (paired with
        // acquire loads in get_code_pointer()) so that background threads that read the
        // new Code pointer do not observe an uninitialized Code object on the heap.

        rt::dcheck!(Internals::has_heap_object_tag(new_object));
        self.entrypoint.store(new_entrypoint, MEMORY_ORDER_RELAXED);
        self.code_object.store(new_object, MEMORY_ORDER_RELEASE);
        rt::dcheck!(!self.is_freelist_or_uninitialized_entry());
    }

    #[inline]
    pub unsafe fn set_entrypoint_pointer(&self, new_entrypoint: usize) {
        rt::dcheck!(new_entrypoint != NULL_ADDRESS);
        self.entrypoint.store(new_entrypoint, MEMORY_ORDER_RELAXED);
    }

    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn make_freelist_entry(&self, next_entry_index: u32) {
        let payload = Self::FREE_ENTRY_TAG | next_entry_index as usize;
        self.entrypoint.store(payload, MEMORY_ORDER_RELEASE);
        self.code_object.store(NULL_ADDRESS, MEMORY_ORDER_RELAXED);
        self.encoded_word.store(Self::PARAMETER_COUNT_MASK as usize, MEMORY_ORDER_RELAXED);
        // DCHECK(is_freelist_entry());
    }

    /// Helper to check if an entry is a freelist entry using an already-loaded
    /// entrypoint value.
    #[inline]
    pub unsafe fn is_freelist_entry(&self, entrypoint: usize) -> bool {
        (entrypoint & Self::FREE_ENTRY_TAG) == Self::FREE_ENTRY_TAG
    }

    /// Returns true if this entry was never used since its segment was allocated,
    /// and so is zero-filled.
    #[inline]
    pub unsafe fn is_uninitialized_entry(&self) -> bool { self.entrypoint.load(MEMORY_ORDER_RELAXED) == NULL_ADDRESS }

    /// Returns true if this entry is a freelist entry or an uninitialized
    /// (zero-filled) entry.
    #[inline]
    pub unsafe fn is_freelist_or_uninitialized_entry(&self) -> bool {
        let entrypoint = self.entrypoint.load(MEMORY_ORDER_ACQUIRE);
        entrypoint == NULL_ADDRESS || self.is_freelist_entry(entrypoint)
    }

    /// Get the index of the next entry on the freelist. This method may be
    /// called even when the entry is not a freelist entry. However, the result
    /// is only valid if this is a freelist entry. This behaviour is required
    /// for efficient entry allocation, see TryAllocateEntryFromFreelist.
    #[inline]
    pub unsafe fn get_next_freelist_entry_index(&self) -> optional_2<u32> {
        let entrypoint = self.entrypoint.load(MEMORY_ORDER_RELAXED);
        // The entry may have been concurrently claimed and overwritten by another
        // allocation, or corrupted from within the sandbox. Return nullopt so the
        // allocator's compare-exchange fails: a benign allocation race then retries,
        // while a corrupted entry that reaches a successful allocation is caught by
        // the CHECK_IMPLIES in TryAllocateEntryFromFreelist.
        if !self.is_freelist_entry(entrypoint) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        let next_freelist_entry = entrypoint as u32;
        rt::dcheck!((next_freelist_entry as usize) < MAX_JS_DISPATCH_ENTRIES);
        optional_2::from_value(next_freelist_entry)
    }

    /// Mark this entry as alive during garbage collection.
    #[inline]
    pub unsafe fn mark(&self) { self.encoded_word.fetch_or(Self::MARKING_BIT, MEMORY_ORDER_RELAXED); }

    /// Unmark this entry during sweeping.
    #[inline]
    pub unsafe fn unmark(&self) {
        rt::dcheck!(Isolate::Current().heap_mut().is_in_gc());
        let mut value = self.encoded_word.load(MEMORY_ORDER_RELAXED);
        value &= !Self::MARKING_BIT;
        self.encoded_word.store(value, MEMORY_ORDER_RELAXED);
    }

    /// Test whether this entry is currently marked as alive.
    #[inline]
    pub unsafe fn is_marked(&self) -> bool {
        let value = self.encoded_word.load(MEMORY_ORDER_RELAXED);
        (value & Self::MARKING_BIT) != 0
    }
}

impl JSDispatchTable {
    /// Retrieves the entrypoint of the entry referenced by the given handle.
    #[inline]
    pub unsafe fn get_entrypoint(&self, handle: JSDispatchHandle) -> usize {
        let index = Self::handle_to_index(handle);
        self.at_mut(index).get_entrypoint()
    }

    /// Returns the address of the Code object stored in the specified entry.
    #[inline]
    pub unsafe fn get_code_address(&self, handle: JSDispatchHandle) -> usize {
        let index = Self::handle_to_index(handle);
        let ptr = self.at_mut(index).get_code_pointer();
        rt::dcheck!(Internals::has_heap_object_tag(ptr));
        ptr
    }

    /// Retrieves the parameter count of the entry referenced by the given handle.
    #[inline]
    pub unsafe fn get_parameter_count(&self, handle: JSDispatchHandle) -> u16 {
        let index = Self::handle_to_index(handle);
        self.at_mut(index).get_parameter_count()
    }

    /// Marks the specified entry as alive.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn mark(&self, handle: JSDispatchHandle) {
        let index = Self::handle_to_index(handle);
        // The read-only space is immortal and cannot be written to.
        if index < ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX {
            return;
        }
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable write".p()));
        self.at_mut(index).mark();
    }

    #[inline]
    pub unsafe fn is_marked(&self, handle: JSDispatchHandle) -> bool {
        let index = Self::handle_to_index(handle);
        // The read-only space is immortal and always considered alive.
        if index < ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX {
            return true;
        }
        self.at_mut(index).is_marked()
    }

    /// Iterate over all active entries in the given space.
    ///
    /// The callback function will be invoked once for every entry that is
    /// currently in use, i.e. has been allocated and not yet freed, and will
    /// receive the handle of that entry.
    pub unsafe fn iterate_active_entries_in(
        &self,
        space: Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>>,
        callback: impl Fn(JSDispatchHandle) + Copy,
    ) {
        self.iterate_entries_in::<{ SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT }>(
            space,
            move |index: u32| {
                if !self.at_mut(index).is_freelist_or_uninitialized_entry() {
                    callback(Self::index_to_handle(index));
                }
            },
        );
    }

    /// Frees all unmarked entries in the given space.
    ///
    /// This method must only be called while mutator threads are stopped as it is
    /// not safe to allocate table entries while a space is being swept.
    ///
    /// Returns the number of live entries after sweeping.
    pub unsafe fn sweep(
        &self,
        space: Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>>,
        counters: Ptr<Counters>,
        callback: impl Fn(Ptr<JSDispatchEntry>) + Copy,
    ) -> u32 {
        let num_live_entries = self.generic_sweep_with_callback(space, callback);
        counters.js_dispatch_table_entries_count().add_sample(num_live_entries as i32);
        num_live_entries
    }

    /// LINT.IfChange(is_compatible_code)
    #[inline]
    pub unsafe fn is_compatible_code(code: Tagged<Code>, parameter_count: u16) -> bool {
        if code.entrypoint_tag() != JS_ENTRYPOINT_TAG {
            // Target code doesn't use JS linkage. This cannot be valid.
            return false;
        }
        // DCHECK_IMPLIES(code->is_builtin(), Builtins::has_js_linkage(code->builtin_id()));
        if code.parameter_count() == parameter_count {
            // DCHECK_IMPLIES(code->is_builtin(), parameter_count == Builtins::get_formal_parameter_count(code->builtin_id()));
            // Dispatch entry and code have the same signature. This is correct.
            return true;
        }
        // Signature mismatch. This is mostly not safe, except for certain varargs
        // builtins which are able to correctly handle such a mismatch. Examples
        // include builtins like the InterpreterEntryTrampoline or the JSToWasm
        // wrappers which determine their actual parameter count at runtime (see
        // CodeStubAssembler::emit_builtin_prolog()), or internal builtins that end up
        // tailcalling into other code such as compile_lazy.
        //
        // Currently, we also allow this for testing code (from our test suites).
        // TODO(saelo): maybe we should also forbid this just to be sure.
        if matches!(code.kind(), CodeKind::FOR_TESTING_JS) {
            return true;
        }
        // DCHECK(code->is_builtin());
        // DCHECK_EQ(code->parameter_count(), kDontAdaptArgumentsSentinel);
        Builtins::IsJSTrampoline(code.builtin_id())
    }
}

impl JSDispatchEntry {
    pub unsafe fn check_field_offsets() {}
}

impl JSDispatchTable {
    /// Verifies that all entries in the given space are valid.
    ///
    /// In practice, this means that every active entry must point to a valid
    /// (e.g. not freed or corrupted) object of the expected type. As a general
    /// rule, the table must be in a consistent state (and so pass verification)
    /// whenever we can execute JS or Wasm code.
    pub unsafe fn verify(
        &self,
        isolate: Ptr<Isolate>,
        space: Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>>,
    ) {
        self.iterate_entries_in::<{ SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT }>(
            space,
            move |index: u32| {
                let entry = self.at_mut(index);
                if entry.is_freelist_or_uninitialized_entry() {
                    return;
                }
                // 1. The object must be a valid Code object.
                let obj = TaggedObject::with_usize(entry.get_code_pointer());
                check!(
                    is::<Object, _, CastTraitsImpl<Code>, CastTraitsCode, (), _, CastTraitsCode, (), _, _, _, _>(obj),
                    c"Is<Code>(obj)"
                );
                let code = trusted_cast::<Code, Object, _, Tagged<Code>>(obj);
                // 2. The code must be compatible with the entry's parameter count.
                let parameter_count = entry.get_parameter_count();
                check!(Self::is_compatible_code(code, parameter_count), c"IsCompatibleCode(code, parameter_count)");
            },
        );
    }

    pub unsafe fn print_entry(&self, handle: JSDispatchHandle) {
        let index = Self::handle_to_index(handle);
        printf(c"JSDispatchEntry (handle: %u) @ %p\n".p(), rt::va!(*handle.value_mut(), self.at_mut(index)));
        printf(c"* code %p\n".p(), rt::va!(Ptr::new(self.get_code(handle).base.address() as *mut rt::c_void)));
        printf(c"* params %d\n".p(), rt::va!(self.at_mut(Self::handle_to_index(handle)).get_parameter_count() as i32));
        printf(c"* entrypoint %p\n".p(), rt::va!(Ptr::new(self.get_entrypoint(handle) as *mut rt::c_void)));
    }

    pub unsafe fn print_current_tiering_request(
        &self,
        handle: JSDispatchHandle,
        isolate: Ptr<Isolate>,
        os: Ptr<ostream>,
    ) {
        if self.is_tiering_requested_with_builtin(handle, tiering_builtin::START_MAGLEV_OPTIMIZE_JOB, isolate) {
            print_str(os, c"StartMaglevOptimizeJob".p());
            return;
        }
        if self.is_tiering_requested_with_builtin(handle, tiering_builtin::OPTIMIZE_MAGLEV_EAGER, isolate) {
            print_str(os, c"OptimizeMaglevEager".p());
            return;
        }
        if self.is_tiering_requested_with_builtin(handle, tiering_builtin::START_TURBOFAN_OPTIMIZE_JOB, isolate) {
            print_str(os, c"StartTurbofanOptimizeJob".p());
            return;
        }
        if self.is_tiering_requested_with_builtin(handle, tiering_builtin::OPTIMIZE_TURBOFAN_EAGER, isolate) {
            print_str(os, c"OptimizeTurbofanEager".p());
            return;
        }
        if self.is_tiering_requested_with_builtin(handle, tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION, isolate) {
            print_str(os, c"FunctionLogNextExecution".p());
            return;
        }
        if self.is_tiering_requested_with_builtin(handle, tiering_builtin::MARK_REOPTIMIZE_LAZY_DEOPTIMIZED, isolate) {
            print_str(os, c"MarkReoptimizeLazyDeoptimized".p());
            return;
        }
        if self.is_tiering_requested_with_builtin(handle, tiering_builtin::MARK_LAZY_DEOPTIMIZED, isolate) {
            print_str(os, c"MarkLazyDeoptimized".p());
            return;
        }
        if self.is_tiering_requested_with_builtin(handle, tiering_builtin::MARK_FLUSHED, isolate) {
            print_str(os, c"MarkFlushed".p());
            return;
        }
    }
}
