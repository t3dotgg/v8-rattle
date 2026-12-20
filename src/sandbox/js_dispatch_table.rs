// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/js-dispatch-table-inl.h, src/sandbox/js-dispatch-table.cc, src/sandbox/js-dispatch-table.h

use std::ptr;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, Internals, NULL_ADDRESS};
use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base,
    __cxx_atomic_base_impl, atomic,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string_view::string_view;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::JSDispatchHandle;
use crate::src::base::synchronization_point_support::synchronization_point_test_only;
use crate::src::builtins::builtins::{Builtins, TieringBuiltin, tiering_builtin};
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{JS_DISPATCH_HANDLE_SHIFT, JS_DISPATCH_TABLE_ENTRY_SIZE, SYSTEM_POINTER_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{CastTraitsImpl, is, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::objects::{CastTraitsCode, Object, WriteBarrierMode};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::code_entrypoint_tag::JS_ENTRYPOINT_TAG;
use crate::src::sandbox::external_entity_table::{
    ExternalEntityTable, ExternalEntityTableSpace, GetNextFreelistEntryIndex, INTERNAL_NULL_ENTRY_INDEX,
};
use crate::src::sandbox::segmented_table::{MakeFreelistEntry_2, SegmentedTable, SegmentedTableBase};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::utils::utils::printf;
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAX_JS_DISPATCH_ENTRIES, src::heap::heap::Heap, src::heap::heap_layout::HeapLayout};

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
    pub entrypoint: atomic<usize, AtomicBaseTrue<usize>>,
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
    pub code_object: atomic<usize, AtomicBaseTrue<usize>>,
    pub encoded_word: atomic<usize, AtomicBaseTrue<usize>>,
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

    /// The base address of this table, for use in JIT compilers.
    #[inline]
    pub unsafe fn base_address(this: *const Self) -> usize {
        SegmentedTableBase::base(&raw const (*this).base.base.base)
    }

    #[inline]
    pub unsafe fn handle_to_index(mut handle: JSDispatchHandle) -> u32 {
        let index = *JSDispatchHandle::value_mut(&raw mut handle) >> JS_DISPATCH_HANDLE_SHIFT;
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
        this: *mut Self,
        object: usize,
        entrypoint: usize,
        parameter_count: u16,
        mark_as_alive: bool,
    ) {
        rt::dcheck!(Self::is_freelist_entry(this));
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

        __atomic_base::store(&raw mut (*this).encoded_word.base.base, payload, MEMORY_ORDER_RELAXED);
        __atomic_base::store(
            &raw mut (*this).code_object.base.base,
            object | HEAP_OBJECT_TAG as usize,
            MEMORY_ORDER_RELEASE,
        );
        synchronization_point_test_only!(string_view::of(c"JSDispatchEntryMake"));
        __atomic_base::store(&raw mut (*this).entrypoint.base.base, entrypoint, MEMORY_ORDER_RELEASE);
        rt::dcheck!(!Self::is_freelist_or_uninitialized_entry(this));
    }

    #[inline]
    // DCHECK(!is_freelist_or_uninitialized_entry());
    pub unsafe fn get_entrypoint(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).entrypoint.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn get_code_pointer(this: *const Self) -> usize {
        rt::dcheck!(!Self::is_freelist_or_uninitialized_entry(this));
        // Use acquire loads (paired with release stores in make_js_dispatch_entry() and
        // set_code_and_entrypoint_pointer()) to ensure the target Code object's fields on
        // the heap are visible before dereferencing the returned pointer.

        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).code_object.base.base,
            MEMORY_ORDER_ACQUIRE,
        )
    }

    #[inline]
    pub unsafe fn get_code(this: *const Self) -> Tagged<Code> {
        trusted_cast::<Code, Object, _, _>(TaggedObject::with_usize(Self::get_code_pointer(this)))
    }

    #[inline]
    pub unsafe fn get_parameter_count(this: *const Self) -> u16 {
        // Loading a pointer out of a freed or uninitialized entry will always result
        // in an invalid pointer (e.g. upper bits set or nullptr). However, here we're
        // just loading an integer (the parameter count), so we must ensure that we're
        // not getting that from a freed or uninitialized (zero-filled) entry.
        check!(!Self::is_freelist_or_uninitialized_entry(this), c"!IsFreelistOrUninitializedEntry()");
        const { assert!(Self::PARAMETER_COUNT_MASK != 0) };
        let payload = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).encoded_word.base.base,
            MEMORY_ORDER_RELAXED,
        );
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
    pub unsafe fn get_code(this: *mut Self, handle: JSDispatchHandle) -> Tagged<Code> {
        let index = Self::handle_to_index(handle);
        JSDispatchEntry::get_code(SegmentedTable::at_mut(&raw mut (*this).base.base, index))
    }

    /// NB: Callee must use WriteBarrier::for_js_dispatch_handle or similar.
    #[inline]
    pub unsafe fn set_code_no_write_barrier(
        this: *mut Self,
        handle: JSDispatchHandle,
        new_code: Tagged<Code>,
        isolate: *mut Isolate,
    ) {
        Self::set_code_and_entrypoint_no_write_barrier(
            this,
            handle,
            new_code,
            Code::instruction_start(new_code.arrow()),
            isolate,
        );
    }

    /// Updates the entry referenced by the given handle to the given Code and its
    /// entrypoint. The code must be compatible with the specified entry. In
    /// particular, the two must use the same parameter count.
    #[inline]
    pub unsafe fn set_code(
        this: *mut Self,
        handle: JSDispatchHandle,
        new_code: Tagged<Code>,
        host: TaggedHeapObject,
        isolate: *mut Isolate,
        mode: WriteBarrierMode,
    ) {
        Self::set_code_no_write_barrier(this, handle, new_code, isolate);
        WriteBarrier::for_js_dispatch_handle(host, handle, mode);
    }

    #[inline]
    pub unsafe fn set_code_keep_tiering_request_no_write_barrier(
        this: *mut Self,
        handle: JSDispatchHandle,
        new_code: Tagged<Code>,
        isolate: *mut Isolate,
    ) {
        if Self::is_tiering_requested(this, handle) {
            Self::set_code_and_entrypoint_no_write_barrier(
                this,
                handle,
                new_code,
                Self::get_entrypoint(this, handle),
                isolate,
            );
        } else {
            Self::set_code_and_entrypoint_no_write_barrier(
                this,
                handle,
                new_code,
                Code::instruction_start(new_code.arrow()),
                isolate,
            );
        }
    }

    #[inline]
    pub unsafe fn set_code_keep_tiering_request(
        this: *mut Self,
        handle: JSDispatchHandle,
        new_code: Tagged<Code>,
        host: TaggedHeapObject,
        isolate: *mut Isolate,
        mode: WriteBarrierMode,
    ) {
        Self::set_code_keep_tiering_request_no_write_barrier(this, handle, new_code, isolate);
        WriteBarrier::for_js_dispatch_handle(host, handle, mode);
    }

    #[inline]
    pub unsafe fn set_code_and_entrypoint_no_write_barrier(
        this: *mut Self,
        handle: JSDispatchHandle,
        new_code: Tagged<Code>,
        new_entrypoint: usize,
        isolate: *mut Isolate,
    ) {
        rt::dcheck!(new_entrypoint != NULL_ADDRESS);
        sbxcheck!(
            Self::is_compatible_code(new_code, Self::get_parameter_count(this, handle)),
            c"IsCompatibleCode(new_code, GetParameterCount(handle))"
        );
        // The object should be in old space to avoid creating old-to-new references.
        rt::dcheck!(!HeapLayout::in_young_generation_heap_object(new_code.base));
        let index = Self::handle_to_index(handle);
        rt::dcheck!(index >= ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".as_ptr()));
        JSDispatchEntry::set_code_and_entrypoint_pointer(
            SegmentedTable::at_mut(&raw mut (*this).base.base, index),
            new_code.base.base.ptr(),
            new_entrypoint,
            isolate,
        );
    }

    /// Execute a tiering builtin instead of the actual code. Leaves the Code
    /// pointer untouched and changes only the entrypoint.
    #[inline]
    pub unsafe fn set_tiering_request(
        this: *mut Self,
        handle: JSDispatchHandle,
        builtin: TieringBuiltin,
        isolate: *mut Isolate,
    ) {
        // DCHECK(IsValidTieringBuiltin(builtin));
        let index = Self::handle_to_index(handle);
        rt::dcheck!(index >= ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".as_ptr()));
        JSDispatchEntry::set_entrypoint_pointer(
            SegmentedTable::at_mut(&raw mut (*this).base.base, index),
            *Isolate::builtin_entry_table(isolate).offset(builtin as u32 as isize),
        );
    }

    /// Check if and/or which tiering builtin is installed.
    #[inline]
    pub unsafe fn is_tiering_requested(this: *mut Self, handle: JSDispatchHandle) -> bool {
        let index = Self::handle_to_index(handle);
        rt::dcheck!(index >= ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX);
        let entrypoint = JSDispatchEntry::get_entrypoint(SegmentedTable::at_mut(&raw mut (*this).base.base, index));
        let code_entrypoint = Code::instruction_start(
            JSDispatchEntry::get_code(SegmentedTable::at_mut(&raw mut (*this).base.base, index)).arrow(),
        );
        code_entrypoint != entrypoint
    }

    #[inline]
    pub unsafe fn is_tiering_requested_with_builtin(
        this: *mut Self,
        handle: JSDispatchHandle,
        builtin: TieringBuiltin,
        isolate: *mut Isolate,
    ) -> bool {
        let index = Self::handle_to_index(handle);
        rt::dcheck!(index >= ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX);
        let entrypoint = JSDispatchEntry::get_entrypoint(SegmentedTable::at_mut(&raw mut (*this).base.base, index));
        let code_entrypoint = Code::instruction_start(
            JSDispatchEntry::get_code(SegmentedTable::at_mut(&raw mut (*this).base.base, index)).arrow(),
        );
        if entrypoint == code_entrypoint {
            return false;
        }
        entrypoint == EmbeddedData::instruction_start_of(&EmbeddedData::from_blob_with_isolate(isolate), builtin)
    }

    /// Resets the entrypoint to the code's entrypoint.
    #[inline]
    pub unsafe fn reset_tiering_request(this: *mut Self, handle: JSDispatchHandle) {
        let index = Self::handle_to_index(handle);
        rt::dcheck!(index >= ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".as_ptr()));
        JSDispatchEntry::set_entrypoint_pointer(
            SegmentedTable::at_mut(&raw mut (*this).base.base, index),
            Code::instruction_start(
                JSDispatchEntry::get_code(SegmentedTable::at_mut(&raw mut (*this).base.base, index)).arrow(),
            ),
        );
    }

    /// Allocates a new entry in the table and initialize it.
    ///
    /// Note: If possible allocate dispatch handles through the factory.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn allocate_and_initialize_entry(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
        parameter_count: u16,
        new_code: Tagged<Code>,
    ) -> JSDispatchHandle {
        let mut res = Self::try_allocate_and_initialize_entry(this, space, parameter_count, new_code);
        if res.to_bool() {
            return *optional::deref_mut(&raw mut res);
        }
        V8::fatal_process_out_of_memory(
            ptr::null_mut(),
            c"JSDispatchTable::AllocateAndInitializeEntry".as_ptr(),
            NO_OOM_DETAILS.p(),
        )
    }

    #[inline]
    pub unsafe fn try_allocate_and_initialize_entry(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
        parameter_count: u16,
        new_code: Tagged<Code>,
    ) -> optional<JSDispatchHandle> {
        // DCHECK(space->BelongsTo(this));
        // Disabled builtins should be replaced with the Illegal by the caller.
        // This DCHECK is just for convenience, next SBXCHECK(is_compatible_code())
        // will catch disabled builtins anyway.
        // DCHECK(!new_code->is_disabled_builtin());
        // DCHECK_NE(new_code->instruction_start(), NULL_ADDRESS);
        sbxcheck!(Self::is_compatible_code(new_code, parameter_count), c"IsCompatibleCode(new_code, parameter_count)");
        let mut maybe_index = ExternalEntityTable::try_allocate_entry::<
            { SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX },
        >(this as *mut ExternalEntityTable<JSDispatchEntry, 536870912>, space);
        let index: u32 =
            if maybe_index.to_bool() { *optional::deref_mut(&raw mut maybe_index) } else { return optional::new() };
        let entry = SegmentedTable::at_mut(&raw mut (*this).base.base, index);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable initialize".as_ptr()));
        JSDispatchEntry::make_js_dispatch_entry(
            entry,
            new_code.base.address(),
            Code::instruction_start(new_code.arrow()),
            parameter_count,
            ExternalEntityTableSpace::allocate_black(space),
        );
        optional::from_value(Self::index_to_handle(index))
    }
}

impl JSDispatchEntry {
    #[inline]
    pub unsafe fn set_code_and_entrypoint_pointer(
        this: *mut Self,
        new_object: usize,
        new_entrypoint: usize,
        isolate: *mut Isolate,
    ) {
        rt::dcheck!(new_entrypoint != NULL_ADDRESS);
        // Updates to code_object_/encoded_word_ must use release stores (paired with
        // acquire loads in get_code_pointer()) so that background threads that read the
        // new Code pointer do not observe an uninitialized Code object on the heap.

        rt::dcheck!(Internals::has_heap_object_tag(new_object));
        __atomic_base::store(&raw mut (*this).entrypoint.base.base, new_entrypoint, MEMORY_ORDER_RELAXED);
        __atomic_base::store(&raw mut (*this).code_object.base.base, new_object, MEMORY_ORDER_RELEASE);
        rt::dcheck!(!Self::is_freelist_or_uninitialized_entry(this));
    }

    #[inline]
    pub unsafe fn set_entrypoint_pointer(this: *mut Self, new_entrypoint: usize) {
        rt::dcheck!(new_entrypoint != NULL_ADDRESS);
        __atomic_base::store(&raw mut (*this).entrypoint.base.base, new_entrypoint, MEMORY_ORDER_RELAXED);
    }

    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn make_freelist_entry(this: *mut Self, next_entry_index: u32) {
        let payload = Self::FREE_ENTRY_TAG | next_entry_index as usize;
        __atomic_base::store(&raw mut (*this).entrypoint.base.base, payload, MEMORY_ORDER_RELEASE);
        __atomic_base::store(&raw mut (*this).code_object.base.base, NULL_ADDRESS, MEMORY_ORDER_RELAXED);
        __atomic_base::store(
            &raw mut (*this).encoded_word.base.base,
            Self::PARAMETER_COUNT_MASK as usize,
            MEMORY_ORDER_RELAXED,
        );
        rt::dcheck!(Self::is_freelist_entry(this));
    }
}

rt::forward!(JSDispatchEntry as MakeFreelistEntry_2: make_freelist_entry(this: *mut Self, next_entry_index: u32) = Self::make_freelist_entry);

impl JSDispatchEntry {
    /// Helper to check if an entry is a freelist entry using an already-loaded
    /// entrypoint value.
    #[inline]
    pub unsafe fn is_freelist_entry_with_entrypoint(this: *const Self, entrypoint: usize) -> bool {
        (entrypoint & Self::FREE_ENTRY_TAG) == Self::FREE_ENTRY_TAG
    }

    /// Returns true if this entry is a freelist entry.
    #[inline]
    pub unsafe fn is_freelist_entry(this: *const Self) -> bool {
        let entrypoint = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).entrypoint.base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        Self::is_freelist_entry_with_entrypoint(this, entrypoint)
    }

    /// Returns true if this entry is a freelist entry or an uninitialized
    /// (zero-filled) entry.
    #[inline]
    pub unsafe fn is_freelist_or_uninitialized_entry(this: *const Self) -> bool {
        let entrypoint = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).entrypoint.base.base,
            MEMORY_ORDER_ACQUIRE,
        );
        entrypoint == NULL_ADDRESS || Self::is_freelist_entry_with_entrypoint(this, entrypoint)
    }

    /// Get the index of the next entry on the freelist. This method may be
    /// called even when the entry is not a freelist entry. However, the result
    /// is only valid if this is a freelist entry. This behaviour is required
    /// for efficient entry allocation, see try_allocate_entry_from_freelist.
    #[inline]
    pub unsafe fn get_next_freelist_entry_index(this: *const Self) -> optional<u32> {
        let entrypoint = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).entrypoint.base.base,
            MEMORY_ORDER_RELAXED,
        );
        // The entry may have been concurrently claimed and overwritten by another
        // allocation, or corrupted from within the sandbox. Return nullopt so the
        // allocator's compare-exchange fails: a benign allocation race then retries,
        // while a corrupted entry that reaches a successful allocation is caught by
        // the CHECK_IMPLIES in try_allocate_entry_from_freelist.
        if !Self::is_freelist_entry_with_entrypoint(this, entrypoint) {
            return optional::<u32>::from_nullopt_t_u32(NULLOPT);
        }
        let next_freelist_entry = entrypoint as u32;
        rt::dcheck!((next_freelist_entry as usize) < MAX_JS_DISPATCH_ENTRIES);
        optional::from_value(next_freelist_entry)
    }
}

rt::forward!(JSDispatchEntry as GetNextFreelistEntryIndex: get_next_freelist_entry_index(this: *const Self) -> optional<u32> = Self::get_next_freelist_entry_index);

impl JSDispatchEntry {
    /// Mark this entry as alive during garbage collection.
    #[inline]
    pub unsafe fn mark(this: *mut Self) {
        AtomicBaseTrue::fetch_or(&raw mut (*this).encoded_word.base, Self::MARKING_BIT, MEMORY_ORDER_RELAXED);
    }

    /// Unmark this entry during sweeping.
    #[inline]
    pub unsafe fn unmark(this: *mut Self) {
        rt::dcheck!(Heap::is_in_gc(Isolate::heap_mut(Isolate::Current())));
        let mut value = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).encoded_word.base.base,
            MEMORY_ORDER_RELAXED,
        );
        value &= !Self::MARKING_BIT;
        __atomic_base::store(&raw mut (*this).encoded_word.base.base, value, MEMORY_ORDER_RELAXED);
    }

    /// Test whether this entry is currently marked as alive.
    #[inline]
    pub unsafe fn is_marked(this: *const Self) -> bool {
        let value = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).encoded_word.base.base,
            MEMORY_ORDER_RELAXED,
        );
        (value & Self::MARKING_BIT) != 0
    }
}

impl JSDispatchTable {
    /// Retrieves the entrypoint of the entry referenced by the given handle.
    #[inline]
    pub unsafe fn get_entrypoint(this: *mut Self, handle: JSDispatchHandle) -> usize {
        let index = Self::handle_to_index(handle);
        JSDispatchEntry::get_entrypoint(SegmentedTable::at_mut(&raw mut (*this).base.base, index))
    }

    /// Returns the address of the Code object stored in the specified entry.
    #[inline]
    pub unsafe fn get_code_address(this: *mut Self, handle: JSDispatchHandle) -> usize {
        let index = Self::handle_to_index(handle);
        let ptr = JSDispatchEntry::get_code_pointer(SegmentedTable::at_mut(&raw mut (*this).base.base, index));
        rt::dcheck!(Internals::has_heap_object_tag(ptr));
        ptr
    }

    /// Retrieves the parameter count of the entry referenced by the given handle.
    #[inline]
    pub unsafe fn get_parameter_count(this: *mut Self, handle: JSDispatchHandle) -> u16 {
        let index = Self::handle_to_index(handle);
        JSDispatchEntry::get_parameter_count(SegmentedTable::at_mut(&raw mut (*this).base.base, index))
    }

    /// Marks the specified entry as alive.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn mark(this: *mut Self, handle: JSDispatchHandle) {
        let index = Self::handle_to_index(handle);
        // The read-only space is immortal and cannot be written to.
        if index < ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX {
            return;
        }
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable write".as_ptr()));
        JSDispatchEntry::mark(SegmentedTable::at_mut(&raw mut (*this).base.base, index));
    }

    #[inline]
    pub unsafe fn is_marked(this: *mut Self, handle: JSDispatchHandle) -> bool {
        let index = Self::handle_to_index(handle);
        // The read-only space is immortal and always considered alive.
        if index < ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX {
            return true;
        }
        JSDispatchEntry::is_marked(SegmentedTable::at_mut(&raw mut (*this).base.base, index))
    }

    /// Iterate over all active entries in the given space.
    ///
    /// The callback function will be invoked once for every entry that is
    /// currently in use, i.e. has been allocated and not yet freed, and will
    /// receive the handle of that entry.
    pub unsafe fn iterate_active_entries_in(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
        callback: impl Fn(JSDispatchHandle) + Copy,
    ) {
        ExternalEntityTable::iterate_entries_in::<{ SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT }>(
            this as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            space,
            move |index: u32| {
                if !JSDispatchEntry::is_freelist_entry(SegmentedTable::at_mut(&raw mut (*this).base.base, index)) {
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
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
        counters: *mut Counters,
        callback: impl Fn(*mut JSDispatchEntry) + Copy,
    ) -> u32 {
        let num_live_entries = ExternalEntityTable::<JSDispatchEntry, 536870912>::generic_sweep_with_callback(
            this as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            space,
            callback,
        );
        Histogram::add_sample(Counters::js_dispatch_table_entries_count(counters), num_live_entries as i32);
        num_live_entries
    }

    /// LINT.IfChange(is_compatible_code)
    #[inline]
    pub unsafe fn is_compatible_code(code: Tagged<Code>, parameter_count: u16) -> bool {
        if Code::entrypoint_tag(code.arrow()) != JS_ENTRYPOINT_TAG {
            // Target code doesn't use JS linkage. This cannot be valid.
            return false;
        }
        // DCHECK_IMPLIES(code->is_builtin(), Builtins::has_js_linkage(code->builtin_id()));
        if Code::parameter_count(code.arrow()) == parameter_count {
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
        if matches!(Code::kind(code.arrow()), CodeKind::FOR_TESTING_JS) {
            return true;
        }
        // DCHECK(code->is_builtin());
        // DCHECK_EQ(code->parameter_count(), kDontAdaptArgumentsSentinel);
        Builtins::IsJSTrampoline(Code::builtin_id(code.arrow()))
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
        this: *mut Self,
        isolate: *mut Isolate,
        space: *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
    ) {
        ExternalEntityTable::iterate_entries_in::<{ SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT }>(
            this as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            space,
            move |index: u32| {
                let entry = SegmentedTable::at_mut(&raw mut (*this).base.base, index);
                if JSDispatchEntry::is_freelist_entry(entry) {
                    return;
                }
                // 1. The object must be a valid Code object.
                let obj = TaggedObject::with_usize(JSDispatchEntry::get_code_pointer(entry));
                check!(
                    is::<
                        Object,
                        _,
                        CastTraitsImpl<Code>,
                        CastTraitsCode,
                        (),
                        false,
                        (),
                        CastTraitsCode,
                        (),
                        _,
                        _,
                        _,
                        _,
                        _,
                    >(obj),
                    c"Is<Code>(obj)"
                );
                let code = trusted_cast::<Code, Object, _, Tagged<Code>>(obj);
                // 2. The code must be compatible with the entry's parameter count.
                let parameter_count = JSDispatchEntry::get_parameter_count(entry);
                check!(Self::is_compatible_code(code, parameter_count), c"IsCompatibleCode(code, parameter_count)");
            },
        );
    }

    pub unsafe fn print_entry(this: *mut Self, mut handle: JSDispatchHandle) {
        let index = Self::handle_to_index(handle);
        printf(
            c"JSDispatchEntry (handle: %u) @ %p\n".as_ptr(),
            rt::va!(
                *JSDispatchHandle::value_mut(&raw mut handle),
                SegmentedTable::at_mut(&raw mut (*this).base.base, index)
            ),
        );
        printf(c"* code %p\n".as_ptr(), rt::va!(Self::get_code(this, handle).base.address() as *mut rt::c_void));
        printf(
            c"* params %d\n".as_ptr(),
            rt::va!(JSDispatchEntry::get_parameter_count(SegmentedTable::at_mut(
                &raw mut (*this).base.base,
                Self::handle_to_index(handle)
            )) as i32),
        );
        printf(c"* entrypoint %p\n".as_ptr(), rt::va!(Self::get_entrypoint(this, handle) as *mut rt::c_void));
    }

    pub unsafe fn print_current_tiering_request(
        this: *mut Self,
        handle: JSDispatchHandle,
        isolate: *mut Isolate,
        os: *mut ostream,
    ) {
        if Self::is_tiering_requested_with_builtin(this, handle, tiering_builtin::START_MAGLEV_OPTIMIZE_JOB, isolate) {
            print_str(os, c"StartMaglevOptimizeJob".as_ptr());
            return;
        }
        if Self::is_tiering_requested_with_builtin(this, handle, tiering_builtin::OPTIMIZE_MAGLEV_EAGER, isolate) {
            print_str(os, c"OptimizeMaglevEager".as_ptr());
            return;
        }
        if Self::is_tiering_requested_with_builtin(this, handle, tiering_builtin::START_TURBOFAN_OPTIMIZE_JOB, isolate)
        {
            print_str(os, c"StartTurbofanOptimizeJob".as_ptr());
            return;
        }
        if Self::is_tiering_requested_with_builtin(this, handle, tiering_builtin::OPTIMIZE_TURBOFAN_EAGER, isolate) {
            print_str(os, c"OptimizeTurbofanEager".as_ptr());
            return;
        }
        if Self::is_tiering_requested_with_builtin(this, handle, tiering_builtin::FUNCTION_LOG_NEXT_EXECUTION, isolate)
        {
            print_str(os, c"FunctionLogNextExecution".as_ptr());
            return;
        }
        if Self::is_tiering_requested_with_builtin(
            this,
            handle,
            tiering_builtin::MARK_REOPTIMIZE_LAZY_DEOPTIMIZED,
            isolate,
        ) {
            print_str(os, c"MarkReoptimizeLazyDeoptimized".as_ptr());
            return;
        }
        if Self::is_tiering_requested_with_builtin(this, handle, tiering_builtin::MARK_LAZY_DEOPTIMIZED, isolate) {
            print_str(os, c"MarkLazyDeoptimized".as_ptr());
            return;
        }
        if Self::is_tiering_requested_with_builtin(this, handle, tiering_builtin::MARK_FLUSHED, isolate) {
            print_str(os, c"MarkFlushed".as_ptr());
            return;
        }
    }
}
