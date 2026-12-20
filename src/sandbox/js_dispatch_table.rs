// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/js-dispatch-table-inl.h, src/sandbox/js-dispatch-table.cc, src/sandbox/js-dispatch-table.h

use crate::include::v8_internal::{HEAP_OBJECT_TAG, Internals, NULL_ADDRESS};
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE,
};
use crate::lib::optional::{NULLOPT, OptionalJSDispatchHandle, optional};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::logging::check;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::builtins::builtins::{Builtins, TieringBuiltin, tiering_builtin};
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::common::globals::{JS_DISPATCH_HANDLE_SHIFT, JS_DISPATCH_TABLE_ENTRY_SIZE, SYSTEM_POINTER_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::mark_compact::{Call_4, MarkCompactCollectorClearNonLiveReferencesClosure_19};
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{CastTraitsImpl, is, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::objects::{CastTraitsCode, Object, WriteBarrierMode};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::code_entrypoint_tag::JS_ENTRYPOINT_TAG;
use crate::src::sandbox::cppheap_pointer_table::{Call, GetNextFreelistEntryIndex};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTableSpace, INTERNAL_NULL_ENTRY_INDEX};
use crate::src::sandbox::segmented_table::{SegmentedTable, SegmentedTableBase};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::utils::utils::print_f;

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
    pub entrypoint: AtomicUsize,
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
    pub code_object: AtomicUsize,
    pub encoded_word: AtomicUsize,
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
// Using `external_reference_as_operand(IsolateFieldId::JSDispatchTable)` in the
// macro assembler to get the table's base address relies the offset being 0.
const _: () = assert!(Internals::EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET == 0);

impl JSDispatchTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ExternalEntityTable::<JSDispatchEntry, 536870912>::new() } }

    // Can be used to statically predict the handles if the pre allocated entries
    // are in the overall first read only segment of the whole table.

    #[inline]
    pub unsafe fn get_static_handle_for_read_only_segment_entry(
        index: i32,
    ) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        Self::index_to_handle((INTERNAL_NULL_ENTRY_INDEX + 1).wrapping_add(index as u32))
    }

    /// The base address of this table, for use in JIT compilers.
    #[inline]
    pub unsafe fn base_address(this: *const Self) -> usize {
        SegmentedTableBase::base(&raw const (*this).base.base.base)
    }

    #[inline]
    pub unsafe fn handle_to_index(mut handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> u32 {
        let index = *StrongAlias::<JSDispatchHandleAliasTag, u32>::value(&raw mut handle) >> JS_DISPATCH_HANDLE_SHIFT;
        index
    }

    #[inline]
    pub unsafe fn index_to_handle(index: u32) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        let handle = StrongAlias::<JSDispatchHandleAliasTag, u32>::from_move(index << JS_DISPATCH_HANDLE_SHIFT);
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
        let mut payload = parameter_count as usize;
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

        AtomicBaseUsize::store(&raw mut (*this).encoded_word.base.base, payload, MEMORY_ORDER_RELAXED);
        AtomicBaseUsize::store(
            &raw mut (*this).code_object.base.base,
            object | HEAP_OBJECT_TAG as usize,
            MEMORY_ORDER_RELEASE,
        );
        SynchronizationPointSupport::block_if_requested(
            SynchronizationPointSupport::get(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"JSDispatchEntryMake".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            },
        );
        AtomicBaseUsize::store(&raw mut (*this).entrypoint.base.base, entrypoint, MEMORY_ORDER_RELEASE);
    }

    #[inline]
    pub unsafe fn get_entrypoint(this: *const Self) -> usize {
        AtomicBaseUsize::load(&raw const (*this).entrypoint.base.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn get_code_pointer(this: *const Self) -> usize {
        // Use acquire loads (paired with release stores in make_js_dispatch_entry() and
        // set_code_and_entrypoint_pointer()) to ensure the target Code object's fields on
        // the heap are visible before dereferencing the returned pointer.

        AtomicBaseUsize::load(&raw const (*this).code_object.base.base, MEMORY_ORDER_ACQUIRE)
    }

    #[inline]
    pub unsafe fn get_code(this: *const Self) -> Tagged<Code> {
        trusted_cast::<TaggedObject, Tagged<Code>, Code, Object>(TaggedObject::with_o(Self::get_code_pointer(this)))
    }

    #[inline]
    pub unsafe fn get_parameter_count(this: *const Self) -> u16 {
        // Loading a pointer out of a freed or uninitialized entry will always result
        // in an invalid pointer (e.g. upper bits set or nullptr). However, here we're
        // just loading an integer (the parameter count), so we must ensure that we're
        // not getting that from a freed or uninitialized (zero-filled) entry.
        check!(!Self::is_freelist_or_uninitialized_entry(this), c"!IsFreelistOrUninitializedEntry()");
        const { assert!(Self::PARAMETER_COUNT_MASK != 0) };
        let payload = AtomicBaseUsize::load(&raw const (*this).encoded_word.base.base, MEMORY_ORDER_RELAXED);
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
    pub unsafe fn get_code(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> Tagged<Code> {
        let index = Self::handle_to_index(handle);
        JSDispatchEntry::get_code(SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index))
    }

    /// NB: Callee must use WriteBarrier::for_js_dispatch_handle or similar.
    #[inline]
    pub unsafe fn set_code_no_write_barrier(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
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
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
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
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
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
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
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
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        new_code: Tagged<Code>,
        new_entrypoint: usize,
        isolate: *mut Isolate,
    ) {
        sbxcheck!(
            Self::is_compatible_code(new_code, Self::get_parameter_count(this, handle)),
            c"IsCompatibleCode(new_code, GetParameterCount(handle))"
        );
        // The object should be in old space to avoid creating old-to-new references.
        let index = Self::handle_to_index(handle);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".as_ptr()));
        JSDispatchEntry::set_code_and_entrypoint_pointer(
            SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index),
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
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        builtin: TieringBuiltin,
        isolate: *mut Isolate,
    ) {
        let index = Self::handle_to_index(handle);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".as_ptr()));
        JSDispatchEntry::set_entrypoint_pointer(
            SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index),
            *Isolate::builtin_entry_table(isolate).offset(builtin as u32 as isize),
        );
    }

    /// Check if and/or which tiering builtin is installed.
    #[inline]
    pub unsafe fn is_tiering_requested(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> bool {
        let index = Self::handle_to_index(handle);
        let entrypoint = JSDispatchEntry::get_entrypoint(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ));
        let code_entrypoint = Code::instruction_start(
            JSDispatchEntry::get_code(SegmentedTable::<JSDispatchEntry, 536870912>::at(
                &raw mut (*this).base.base,
                index,
            ))
            .arrow(),
        );
        code_entrypoint != entrypoint
    }

    #[inline]
    pub unsafe fn is_tiering_requested_with_builtin(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        builtin: TieringBuiltin,
        isolate: *mut Isolate,
    ) -> bool {
        let index = Self::handle_to_index(handle);
        let entrypoint = JSDispatchEntry::get_entrypoint(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ));
        let code_entrypoint = Code::instruction_start(
            JSDispatchEntry::get_code(SegmentedTable::<JSDispatchEntry, 536870912>::at(
                &raw mut (*this).base.base,
                index,
            ))
            .arrow(),
        );
        if entrypoint == code_entrypoint {
            return false;
        }
        entrypoint == EmbeddedData::instruction_start_of(&EmbeddedData::from_blob_with_isolate(isolate), builtin)
    }

    /// Resets the entrypoint to the code's entrypoint.
    #[inline]
    pub unsafe fn reset_tiering_request(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) {
        let index = Self::handle_to_index(handle);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable update".as_ptr()));
        JSDispatchEntry::set_entrypoint_pointer(
            SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index),
            Code::instruction_start(
                JSDispatchEntry::get_code(SegmentedTable::<JSDispatchEntry, 536870912>::at(
                    &raw mut (*this).base.base,
                    index,
                ))
                .arrow(),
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
    ) -> StrongAlias<JSDispatchHandleAliasTag, u32> {
        let mut res = Self::try_allocate_and_initialize_entry(this, space, parameter_count, new_code);
        if res.to_bool() {
            return *OptionalJSDispatchHandle::deref_mut(&raw mut res);
        }
        V8::fatal_process_out_of_memory(
            std::ptr::null_mut::<Isolate>(),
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
    ) -> OptionalJSDispatchHandle {
        // Disabled builtins should be replaced with the Illegal by the caller.
        // This DCHECK is just for convenience, next SBXCHECK(is_compatible_code())
        // will catch disabled builtins anyway.
        sbxcheck!(Self::is_compatible_code(new_code, parameter_count), c"IsCompatibleCode(new_code, parameter_count)");
        let mut maybe_index = ExternalEntityTable::<JSDispatchEntry, 536870912>::try_allocate_entry::<
            { SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX },
        >(this as *mut ExternalEntityTable<JSDispatchEntry, 536870912>, space);
        let index: u32 = if maybe_index.to_bool() {
            *optional::<u32>::deref_mut(&raw mut maybe_index)
        } else {
            return OptionalJSDispatchHandle::new();
        };
        let entry = SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index);
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable initialize".as_ptr()));
        JSDispatchEntry::make_js_dispatch_entry(
            entry,
            new_code.base.address(),
            Code::instruction_start(new_code.arrow()),
            parameter_count,
            ExternalEntityTableSpace::<JSDispatchEntry, 536870912>::allocate_black(space),
        );
        OptionalJSDispatchHandle::from_v(Self::index_to_handle(index))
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
        // Updates to code_object_/encoded_word_ must use release stores (paired with
        // acquire loads in get_code_pointer()) so that background threads that read the
        // new Code pointer do not observe an uninitialized Code object on the heap.

        AtomicBaseUsize::store(&raw mut (*this).entrypoint.base.base, new_entrypoint, MEMORY_ORDER_RELAXED);
        AtomicBaseUsize::store(&raw mut (*this).code_object.base.base, new_object, MEMORY_ORDER_RELEASE);
    }

    #[inline]
    pub unsafe fn set_entrypoint_pointer(this: *mut Self, new_entrypoint: usize) {
        AtomicBaseUsize::store(&raw mut (*this).entrypoint.base.base, new_entrypoint, MEMORY_ORDER_RELAXED);
    }
}

pub trait MakeFreelistEntry: Sized {
    unsafe fn make_freelist_entry(this: *mut Self, next_entry_index: u32);
}

impl JSDispatchEntry {
    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn make_freelist_entry(this: *mut Self, next_entry_index: u32) {
        let payload = Self::FREE_ENTRY_TAG | next_entry_index as usize;
        AtomicBaseUsize::store(&raw mut (*this).entrypoint.base.base, payload, MEMORY_ORDER_RELEASE);
        AtomicBaseUsize::store(&raw mut (*this).code_object.base.base, NULL_ADDRESS, MEMORY_ORDER_RELAXED);
        AtomicBaseUsize::store(
            &raw mut (*this).encoded_word.base.base,
            Self::PARAMETER_COUNT_MASK as usize,
            MEMORY_ORDER_RELAXED,
        );
    }
}

impl MakeFreelistEntry for JSDispatchEntry {
    #[inline(always)]
    unsafe fn make_freelist_entry(this: *mut Self, next_entry_index: u32) {
        JSDispatchEntry::make_freelist_entry(this, next_entry_index)
    }
}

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
        let entrypoint = AtomicBaseUsize::load(&raw const (*this).entrypoint.base.base, MEMORY_ORDER_ACQUIRE);
        Self::is_freelist_entry_with_entrypoint(this, entrypoint)
    }

    /// Returns true if this entry is a freelist entry or an uninitialized
    /// (zero-filled) entry.
    #[inline]
    pub unsafe fn is_freelist_or_uninitialized_entry(this: *const Self) -> bool {
        let entrypoint = AtomicBaseUsize::load(&raw const (*this).entrypoint.base.base, MEMORY_ORDER_ACQUIRE);
        entrypoint == NULL_ADDRESS || Self::is_freelist_entry_with_entrypoint(this, entrypoint)
    }

    /// Get the index of the next entry on the freelist. This method may be
    /// called even when the entry is not a freelist entry. However, the result
    /// is only valid if this is a freelist entry. This behaviour is required
    /// for efficient entry allocation, see try_allocate_entry_from_freelist.
    #[inline]
    pub unsafe fn get_next_freelist_entry_index(this: *const Self) -> optional<u32> {
        let entrypoint = AtomicBaseUsize::load(&raw const (*this).entrypoint.base.base, MEMORY_ORDER_RELAXED);
        // The entry may have been concurrently claimed and overwritten by another
        // allocation, or corrupted from within the sandbox. Return nullopt so the
        // allocator's compare-exchange fails: a benign allocation race then retries,
        // while a corrupted entry that reaches a successful allocation is caught by
        // the CHECK_IMPLIES in try_allocate_entry_from_freelist.
        if !Self::is_freelist_entry_with_entrypoint(this, entrypoint) {
            return optional::<u32>::from_nullopt_t_u32(NULLOPT);
        }
        let next_freelist_entry = entrypoint as u32;
        optional::from_v(next_freelist_entry)
    }
}

impl GetNextFreelistEntryIndex for JSDispatchEntry {
    #[inline(always)]
    unsafe fn get_next_freelist_entry_index(this: *const Self) -> optional<u32> {
        JSDispatchEntry::get_next_freelist_entry_index(this)
    }
}

impl JSDispatchEntry {
    /// Mark this entry as alive during garbage collection.
    #[inline]
    pub unsafe fn mark(this: *mut Self) {
        AtomicBaseTrue::<usize>::fetch_or(&raw mut (*this).encoded_word.base, Self::MARKING_BIT, MEMORY_ORDER_RELAXED);
    }

    /// Unmark this entry during sweeping.
    #[inline]
    pub unsafe fn unmark(this: *mut Self) {
        let mut value = AtomicBaseUsize::load(&raw const (*this).encoded_word.base.base, MEMORY_ORDER_RELAXED);
        value &= !Self::MARKING_BIT;
        AtomicBaseUsize::store(&raw mut (*this).encoded_word.base.base, value, MEMORY_ORDER_RELAXED);
    }

    /// Test whether this entry is currently marked as alive.
    #[inline]
    pub unsafe fn is_marked(this: *const Self) -> bool {
        let value = AtomicBaseUsize::load(&raw const (*this).encoded_word.base.base, MEMORY_ORDER_RELAXED);
        (value & Self::MARKING_BIT) != 0
    }
}

impl JSDispatchTable {
    /// Retrieves the entrypoint of the entry referenced by the given handle.
    #[inline]
    pub unsafe fn get_entrypoint(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> usize {
        let index = Self::handle_to_index(handle);
        JSDispatchEntry::get_entrypoint(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ))
    }

    /// Returns the address of the Code object stored in the specified entry.
    #[inline]
    pub unsafe fn get_code_address(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> usize {
        let index = Self::handle_to_index(handle);
        let ptr = JSDispatchEntry::get_code_pointer(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ));
        ptr
    }

    /// Retrieves the parameter count of the entry referenced by the given handle.
    #[inline]
    pub unsafe fn get_parameter_count(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> u16 {
        let index = Self::handle_to_index(handle);
        JSDispatchEntry::get_parameter_count(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*this).base.base,
            index,
        ))
    }

    /// Marks the specified entry as alive.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn mark(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) {
        let index = Self::handle_to_index(handle);
        // The read-only space is immortal and cannot be written to.
        if index < ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX {
            return;
        }
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"JSDispatchTable write".as_ptr()));
        JSDispatchEntry::mark(SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index));
    }

    #[inline]
    pub unsafe fn is_marked(this: *mut Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) -> bool {
        let index = Self::handle_to_index(handle);
        // The read-only space is immortal and always considered alive.
        if index < ExternalEntityTable::<JSDispatchEntry, 536870912>::END_OF_READ_ONLY_INDEX {
            return true;
        }
        JSDispatchEntry::is_marked(SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index))
    }

    /// Iterate over all active entries in the given space.
    ///
    /// The callback function will be invoked once for every entry that is
    /// currently in use, i.e. has been allocated and not yet freed, and will
    /// receive the handle of that entry.
    pub unsafe fn iterate_active_entries_in<Callback: Copy>(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
        mut callback: Callback,
    ) where
        Callback: Call_4,
    {
        ExternalEntityTable::<JSDispatchEntry, 536870912>::iterate_entries_in::<
            JSDispatchTableIterateActiveEntriesInClosure<Callback>,
            { SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(
            this as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            space,
            JSDispatchTableIterateActiveEntriesInClosure::<Callback> { this_: this, callback: &raw mut callback },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchTableIterateActiveEntriesInClosure<Callback> {
    pub this_: *mut JSDispatchTable,
    pub callback: *mut Callback,
}

impl<Callback: Copy> JSDispatchTableIterateActiveEntriesInClosure<Callback> {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32)
    where
        Callback: Call_4,
    {
        if !JSDispatchEntry::is_freelist_entry(SegmentedTable::<JSDispatchEntry, 536870912>::at(
            &raw mut (*(*this).this_).base.base,
            index,
        )) {
            <Callback as Call_4>::call((*this).callback, JSDispatchTable::index_to_handle(index));
        }
    }
}

impl<Callback: Copy> Call for JSDispatchTableIterateActiveEntriesInClosure<Callback>
where
    Callback: Call_4,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, index: u32) {
        JSDispatchTableIterateActiveEntriesInClosure::<Callback>::call(this, index)
    }
}

impl JSDispatchTable {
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
        callback: MarkCompactCollectorClearNonLiveReferencesClosure_19,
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
    /// static
    #[inline]
    pub unsafe fn is_compatible_code(code: Tagged<Code>, parameter_count: u16) -> bool {
        if Code::entrypoint_tag(code.arrow()) != JS_ENTRYPOINT_TAG {
            // Target code doesn't use JS linkage. This cannot be valid.
            return false;
        }
        if Code::parameter_count(code.arrow()) == parameter_count {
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
        ExternalEntityTable::<JSDispatchEntry, 536870912>::iterate_entries_in::<
            JSDispatchTableVerifyClosure,
            { SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(
            this as *mut ExternalEntityTable<JSDispatchEntry, 536870912>,
            space,
            JSDispatchTableVerifyClosure { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDispatchTableVerifyClosure {
    pub this_: *mut JSDispatchTable,
}

impl JSDispatchTableVerifyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32) {
        let entry = SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*(*this).this_).base.base, index);
        if JSDispatchEntry::is_freelist_entry(entry) {
            return;
        }
        // 1. The object must be a valid Code object.
        let obj = TaggedObject::with_o(JSDispatchEntry::get_code_pointer(entry));
        check!(
            is::<
                TaggedObject,
                CastTraitsImpl<Code>,
                Object,
                CastTraitsCode,
                (),
                false,
                (),
                CastTraitsCode,
                (),
                false,
                (),
                (),
                (),
                (),
            >(obj),
            c"Is<Code>(obj)"
        );
        let code = trusted_cast::<TaggedObject, Tagged<Code>, Code, Object>(obj);
        // 2. The code must be compatible with the entry's parameter count.
        let parameter_count = JSDispatchEntry::get_parameter_count(entry);
        check!(JSDispatchTable::is_compatible_code(code, parameter_count), c"IsCompatibleCode(code, parameter_count)");
    }
}

impl Call for JSDispatchTableVerifyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: u32) { JSDispatchTableVerifyClosure::call(this, index) }
}

impl JSDispatchTable {
    pub unsafe fn print_entry(this: *mut Self, mut handle: StrongAlias<JSDispatchHandleAliasTag, u32>) {
        let index = Self::handle_to_index(handle);
        print_f(
            c"JSDispatchEntry (handle: %u) @ %p\n".as_ptr(),
            rt::va!(
                *StrongAlias::<JSDispatchHandleAliasTag, u32>::value(&raw mut handle),
                SegmentedTable::<JSDispatchEntry, 536870912>::at(&raw mut (*this).base.base, index)
            ),
        );
        print_f(c"* code %p\n".as_ptr(), rt::va!(Self::get_code(this, handle).base.address() as *mut rt::c_void));
        print_f(
            c"* params %d\n".as_ptr(),
            rt::va!(JSDispatchEntry::get_parameter_count(SegmentedTable::<JSDispatchEntry, 536870912>::at(
                &raw mut (*this).base.base,
                Self::handle_to_index(handle)
            )) as i32),
        );
        print_f(c"* entrypoint %p\n".as_ptr(), rt::va!(Self::get_entrypoint(this, handle) as *mut rt::c_void));
    }

    pub unsafe fn print_current_tiering_request(
        this: *mut Self,
        handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        isolate: *mut Isolate,
        os: *mut basic_ostream,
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
