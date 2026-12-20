// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/segmented-table-inl.h, src/sandbox/segmented-table.cc, src/sandbox/segmented-table.h

use crate::include::v8_internal::KB;
use crate::include::v8_platform::{PagePermissions, SharedMemoryHandle, VirtualAddressSpace, VirtualAddressSpaceVtable};
use crate::lib::iterator::{prev, reverse_iterator};
use crate::lib::memory::{UniquePtrVirtualAddressSpace, allocator};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseSegmentBase, OptionalMoveBaseTrue, __optional_copy_base, optional, optional_2,
};
use crate::lib::string::basic_string;
use crate::lib::utility::{exchange, pair};
use crate::src::base::emulated_virtual_address_subspace::EmulatedVirtualAddressSubspace;
use crate::src::base::iterator::Dec;
use crate::src::base::logging::{check, check_le, check_lt_3, check_null, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::base::macros::is_aligned;
use crate::src::common::code_memory_access::{New_2, NopRwxMemoryWriteScope, RwxMemoryWriteScope, ThreadIsolation};
use crate::src::common::globals::POINTER_TABLE_ADDRESS_SPACE_NAME;
#[cfg(feature = "v8")]
use crate::src::copies::base::logging::cmp_eq_impl_u32;
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table;
#[cfg(feature = "v8")]
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTableEntry, MakeFreelistEntry};
#[cfg(feature = "v8")]
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
#[cfg(feature = "v8")]
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
#[cfg(feature = "v8")]
use crate::src::utils::allocation::get_platform_virtual_address_space;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
use rt::offset_of;

/// *
/// A table with a fixed maximum size split into segments.
///
/// The table provides thread-safe methods to allocate and free segments. It is
/// completely agnostic to entries stored on the Segments. See specific
/// subclasses on how these tables are managed on Entry-level.
///
/// The table also provides low-level allocation of read-only segments. Read-only
/// segment handling is assumed to run single-threaded.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBase {
    /// The pointer to the base of the virtual address space backing this table.
    /// All entry accesses happen through this pointer. It is equivalent to
    /// `vas->base()` and is effectively const after initialization since the
    /// backing memory is never reallocated.
    pub base: *mut rt::c_void,
    /// The virtual address space backing this table. This is used to manage the
    /// underlying OS pages, in particular to allocate and free the segments that
    /// make up the table.
    pub vas: *mut VirtualAddressSpace,
    /// Used to keep track of actually used RO segments.
    pub read_only_segments_used: u32,
    /// RO reservation size.
    pub read_only_reservation_size: usize,
}
// The sandbox relies on not being able to access any SegmentedTable out of
// bounds.
const _: () = assert!(SegmentedTableBase::USE_CONTIGUOUS_MEMORY);

impl SegmentedTableBase {
    /// On 64 bit, we use a large address space reservation for the table memory.
    pub const USE_CONTIGUOUS_MEMORY: bool = true;

    pub const SEGMENT_SIZE: usize = (64 * KB) as usize;
}

pub static SEGMENT_SIZE_STATIC: rt::Const<usize> = rt::Const::new(SegmentedTableBase::SEGMENT_SIZE);

impl SegmentedTableBase {
    pub const INTERNAL_READ_ONLY_SEGMENTS_OFFSET: u32 = 0;

    pub const ALIGNMENT: usize = Self::SEGMENT_SIZE;

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: std::ptr::null_mut::<rt::c_void>(),
            vas: std::ptr::null_mut::<VirtualAddressSpace>(),
            read_only_segments_used: 0,
            read_only_reservation_size: 0,
        }
    }

    /// Returns true if this table has been initialized.
    #[inline]
    pub unsafe fn is_initialized(this: *const Self) -> bool { !(*this).vas.is_null() }

    /// Returns the base address of this table.
    #[inline]
    pub unsafe fn base(this: *const Self) -> usize { (*this).base as usize }

    /// Returns the number of read-only segments allocated and in-use.
    #[inline]
    pub unsafe fn read_only_segments_used(this: *const Self) -> u32 { (*this).read_only_segments_used }

    #[inline]
    pub unsafe fn base_offset() -> usize { offset_of!(Self, base) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseSegmentBase {
    /// A segment is identified by its number, which is its offset from the base
    /// of the table divided by the segment size.
    pub number: u32,
}

impl SegmentedTableBaseSegmentBase {
    /// Returns the segment starting at the specified offset from the base of the
    /// table.
    #[inline]
    pub unsafe fn at(offset: u32) -> Self {
        let number = (offset as usize / SegmentedTableBase::SEGMENT_SIZE) as u32;
        Self::new(number)
    }

    /// The segments of a table are numbered sequentially. This method returns
    /// the number of this segment.
    #[inline]
    pub unsafe fn number(self) -> u32 { self.number }

    /// Returns the offset of this segment from the table base.
    #[inline]
    pub unsafe fn offset(self) -> u32 { self.number.wrapping_mul(SegmentedTableBase::SEGMENT_SIZE as u32) }

    /// Segments are ordered by their `number()`.
    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.number < other.number }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.number == other.number }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.number != other.number }

    /// Initialize a segment given its number.
    #[inline]
    pub unsafe fn new(number: u32) -> Self { Self { number } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsealReadOnlySegmentScope {
    pub table: *mut SegmentedTableBase,
}

impl UnsealReadOnlySegmentScope {
    #[inline]
    pub unsafe fn new(table: *mut SegmentedTableBase) -> Self {
        let this = Self { table };
        SegmentedTableBase::unseal_read_only_segments(this.table);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SegmentedTableBase::seal_read_only_segments((*this).table); }
}

impl rt::Destroy for UnsealReadOnlySegmentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnsealReadOnlySegmentScope) { UnsealReadOnlySegmentScope::destroy(this) }
}

/// *
/// A thread-safe table with a fixed maximum size split into segments.
///
/// The table provides thread-safe methods to allocate and free of segments and
/// an inline freelist implementation. Allocation and Freeing of entries is
/// implemented in subclasses since it depends on if the table is manually
/// managed or GCed.
///
/// For the purpose of memory management, the table is partitioned into Segments
/// (for example 64kb memory chunks) that are grouped together in "Spaces". All
/// segments in a space share a freelist, and so entry allocation and garbage
/// collection happen on the level of spaces.
///
/// The Entry type defines how the freelist is represented. For that, it must
/// implement the following methods:
/// - void MakeFreelistEntry(uint32_t next_entry_index)
/// - uint32_t GetNextFreelistEntry()
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable<Entry, const SIZE: usize> {
    pub base: SegmentedTableBase,
    pub _of: std::marker::PhantomData<Entry>,
}

impl<Entry: Copy, const SIZE: usize> SegmentedTable<Entry, SIZE> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTableBase::new(), _of: std::marker::PhantomData } }

    /// Access the entry at the specified index.
    pub unsafe fn at(this: *mut Self, index: u32) -> *mut Entry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut Entry).offset(index as isize)
    }

    pub unsafe fn at_const(this: *const Self, index: u32) -> *const Entry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut Entry).offset(index as isize)
    }

    /// Returns a range that can be used to perform multiple write operations
    /// on the given segment without switching write-protections continuously (if
    /// kIsWriteProtected is true).
    pub unsafe fn get_writable_range<T: Copy>(
        ret: *mut SegmentedTableWritableRange<Entry, SIZE, T>,
        this: *mut Self,
        segment: SegmentedTableSegment<Entry, SIZE>,
    ) where
        T: New_2,
    {
        *ret = SegmentedTableWritableRange::<Entry, SIZE, T>::new(
            SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut Entry,
            segment,
        );
    }

    /// Initialize a table segment with a freelist.
    ///
    /// Note that you don't need to call this function on segments allocated with
    /// `allocate_and_initialize_segment()` since those already get initialized.
    #[cfg(feature = "v8")]
    pub unsafe fn initialize_free_list<const N: usize>(
        this: *mut Self,
        segment: SegmentedTableSegment<Entry, SIZE>,
    ) -> FreelistHead<Entry, SIZE>
    where
        Entry: MakeFreelistEntry,
    {
        let num_entries = N as u32;
        let first = segment.first_entry::<N>();
        let last = segment.last_entry::<N>();
        {
            let mut write_range = rt::room::<SegmentedTableWritableRange<Entry, SIZE>>();
            Self::get_writable_range::<NopRwxMemoryWriteScope>(&raw mut write_range, this, segment);
            let mut it = <SegmentedTableWritableRange<Entry, SIZE>>::begin::<N>(&raw const write_range);
            while it.ne(<SegmentedTableWritableRange<Entry, SIZE>>::end::<N>(&raw const write_range)) {
                <Entry as MakeFreelistEntry>::make_freelist_entry(
                    it.arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                WriteIterator::<Entry, SIZE>::inc(&raw mut it);
            }
        }
        FreelistHead::with_next(first, num_entries)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn initialize_free_list_2<const N: usize>(
        this: *mut Self,
        segment: SegmentedTableSegment<Entry, SIZE>,
    ) -> FreelistHead<Entry, SIZE>
    where
        Entry: js_dispatch_table::MakeFreelistEntry,
    {
        let num_entries = N as u32;
        let first = segment.first_entry::<N>();
        let last = segment.last_entry::<N>();
        {
            let mut write_range = rt::room::<SegmentedTableWritableRange<Entry, SIZE, RwxMemoryWriteScope>>();
            Self::get_writable_range::<RwxMemoryWriteScope>(&raw mut write_range, this, segment);
            let _write_range = rt::guard(&raw mut write_range);
            let mut it =
                SegmentedTableWritableRange::<Entry, SIZE, RwxMemoryWriteScope>::begin::<N>(&raw const write_range);
            while it
                .ne(SegmentedTableWritableRange::<Entry, SIZE, RwxMemoryWriteScope>::end::<N>(&raw const write_range))
            {
                <Entry as js_dispatch_table::MakeFreelistEntry>::make_freelist_entry(
                    it.arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                WriteIterator::<Entry, SIZE>::inc(&raw mut it);
            }
        }
        FreelistHead::with_next(first, num_entries)
    }

    /// Same as above but fails if there is no space left.
    #[cfg(feature = "v8")]
    pub unsafe fn try_allocate_and_initialize_segment(
        this: *mut Self,
    ) -> optional_2<
        pair<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>,
        OptionalMoveBaseTrue<
            pair<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>,
            __optional_copy_base<pair<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>>,
        >,
    >
    where
        Self: InitializeFreeList<Entry, SIZE>,
    {
        let mut segment_base = SegmentedTableBase::try_allocate_segment(this as *mut SegmentedTableBase);
        if !segment_base.to_bool_3() {
            return optional_2::<
                pair<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>,
                OptionalMoveBaseTrue<
                    pair<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>,
                    __optional_copy_base<pair<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>>,
                >,
            >::new();
        }
        let segment = SegmentedTableSegment::<Entry, SIZE>::from(*optional_2::<
            SegmentedTableBaseSegmentBase,
            OptionalMoveBaseSegmentBase,
        >::deref_mut_3(&raw mut segment_base));
        let freelist = <Self as InitializeFreeList<Entry, SIZE>>::initialize_free_list(this, segment);
        optional_2::from_v_move(pair::<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>::with_u1(
            segment, freelist,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableSegment<Entry, const SIZE: usize> {
    pub base: SegmentedTableBaseSegmentBase,
    pub _of: std::marker::PhantomData<Entry>,
}

impl<Entry: Copy, const SIZE: usize> SegmentedTableSegment<Entry, SIZE> {
    /// Returns the segment from the base class.
    #[inline]
    pub unsafe fn from(base: SegmentedTableBaseSegmentBase) -> Self { Self::from_segment_base(base) }

    /// Returns the index of the first entry in this segment.
    #[inline]
    pub unsafe fn first_entry<const N: usize>(self) -> u32 { self.base.number.wrapping_mul(N as u32) }

    /// Return the index of the last entry in this segment.
    #[inline]
    pub unsafe fn last_entry<const N: usize>(self) -> u32 {
        self.first_entry::<N>().wrapping_add(N as u32).wrapping_sub(1)
    }

    /// Initialize a segment given its number.
    #[inline]
    pub unsafe fn new(number: u32) -> Self {
        Self { base: SegmentedTableBaseSegmentBase::new(number), _of: std::marker::PhantomData }
    }

    /// Create from untyped base class.
    #[inline]
    pub unsafe fn from_segment_base(base: SegmentedTableBaseSegmentBase) -> Self {
        Self { base: SegmentedTableBaseSegmentBase::new(base.number()), _of: std::marker::PhantomData }
    }

    /// Returns the segment containing the entry at the given index.
    pub unsafe fn containing<const N: usize>(entry_index: u32) -> Self {
        let number = (entry_index as usize / N) as u32;
        Self::new(number)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreelistHead<Entry, const SIZE: usize> {
    pub next: u32,
    pub length: u32,
    pub _of: std::marker::PhantomData<Entry>,
}

impl<Entry: Copy, const SIZE: usize> FreelistHead<Entry, SIZE> {
    #[inline]
    pub unsafe fn new() -> Self { Self { next: 0, length: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn with_next(next: u32, length: u32) -> Self { Self { next, length, _of: std::marker::PhantomData } }

    /// Returns the index of the next entry on the freelist. Returns zero for an
    /// empty freelist.
    #[inline]
    pub unsafe fn next(self) -> u32 { self.next }

    /// Returns the total length of the freelist.
    #[inline]
    pub unsafe fn length(self) -> u32 { self.length }

    /// Returns whether the freelist is empty, i.e., it's length is zero.
    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.length == 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteIterator<Entry, const SIZE: usize> {
    pub base: *mut Entry,
    pub segment: SegmentedTableSegment<Entry, SIZE>,
    pub index: u32,
}

impl<Entry: Copy, const SIZE: usize> WriteIterator<Entry, SIZE> {
    #[inline]
    pub unsafe fn new(base: *mut Entry, segment: SegmentedTableSegment<Entry, SIZE>, index: u32) -> Self {
        Self { base, segment, index }
    }

    #[inline]
    pub unsafe fn index(self) -> u32 { self.index }

    #[inline]
    pub unsafe fn arrow(self) -> *mut Entry { self.base.offset(self.index as isize) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).index = (*this).index.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        (*this).index = (*this).index.wrapping_sub(1);
        this
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.index != other.index }
}

pub trait Inc: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

impl<Entry: Copy, const SIZE: usize> Inc for WriteIterator<Entry, SIZE> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { WriteIterator::<Entry, SIZE>::inc(this) }
}

impl<Entry: Copy, const SIZE: usize> Dec for WriteIterator<Entry, SIZE> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { WriteIterator::<Entry, SIZE>::dec(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReverseWriteIterator<Entry, const SIZE: usize> {
    pub base: reverse_iterator<WriteIterator<Entry, SIZE>>,
}

impl<Entry: Copy, const SIZE: usize> ReverseWriteIterator<Entry, SIZE> {
    #[inline]
    pub unsafe fn new(p1: WriteIterator<Entry, SIZE>) -> Self {
        Self { base: reverse_iterator::<WriteIterator<Entry, SIZE>>::new(p1) }
    }

    #[inline]
    pub unsafe fn index(self) -> u32 { prev::<WriteIterator<Entry, SIZE>>(self.base.base()).index() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableWritableRange<Entry, const SIZE: usize, T = NopRwxMemoryWriteScope> {
    pub base: *mut Entry,
    pub segment: SegmentedTableSegment<Entry, SIZE>,
    pub write_scope: T,
}

#[cfg(feature = "v8")]
pub type SegmentedTableWritableRangeJSDispatchEntry =
    SegmentedTableWritableRange<JSDispatchEntry, 536870912, RwxMemoryWriteScope>;

impl<Entry: Copy, const SIZE: usize> SegmentedTableWritableRange<Entry, SIZE, RwxMemoryWriteScope> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RwxMemoryWriteScope::destroy(&raw mut (*this).write_scope); }
}

#[cfg(feature = "v8")]
pub type SegmentedTableWritableRangeWasmCodePointerTableEntry =
    SegmentedTableWritableRange<WasmCodePointerTableEntry, 134217728, RwxMemoryWriteScope>;

impl<Entry: Copy, const SIZE: usize, T: Copy> SegmentedTableWritableRange<Entry, SIZE, T> {
    #[inline]
    pub unsafe fn new(base: *mut Entry, segment: SegmentedTableSegment<Entry, SIZE>) -> Self
    where
        T: New_2,
    {
        Self { base, segment, write_scope: <T as New_2>::new(c"pointer table write".as_ptr()) }
    }

    #[inline]
    pub unsafe fn begin<const N: usize>(this: *const Self) -> WriteIterator<Entry, SIZE> {
        WriteIterator::<Entry, SIZE>::new((*this).base, (*this).segment, (*this).segment.first_entry::<N>())
    }

    #[inline]
    pub unsafe fn end<const N: usize>(this: *const Self) -> WriteIterator<Entry, SIZE> {
        WriteIterator::<Entry, SIZE>::new(
            (*this).base,
            (*this).segment,
            (*this).segment.last_entry::<N>().wrapping_add(1),
        )
    }

    #[inline]
    pub unsafe fn rbegin<const N: usize>(this: *const Self) -> ReverseWriteIterator<Entry, SIZE> {
        ReverseWriteIterator::<Entry, SIZE>::new(Self::end::<N>(this))
    }

    #[inline]
    pub unsafe fn rend<const N: usize>(this: *const Self) -> ReverseWriteIterator<Entry, SIZE> {
        ReverseWriteIterator::<Entry, SIZE>::new(Self::begin::<N>(this))
    }
}

#[cfg(feature = "v8")]
impl<Entry: Copy, const SIZE: usize> rt::Destroy for SegmentedTableWritableRange<Entry, SIZE, RwxMemoryWriteScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SegmentedTableWritableRange<Entry, SIZE, RwxMemoryWriteScope>) {
        SegmentedTableWritableRange::<Entry, SIZE, RwxMemoryWriteScope>::destroy(this)
    }
}

pub trait InitializeFreeList<Entry, const SIZE: usize>: Sized {
    unsafe fn initialize_free_list(
        this: *mut Self,
        segment: SegmentedTableSegment<Entry, SIZE>,
    ) -> FreelistHead<Entry, SIZE>;
}

#[cfg(feature = "v8")]
impl InitializeFreeList<CppHeapPointerTableEntry, 536870912> for SegmentedTable<CppHeapPointerTableEntry, 536870912> {
    #[inline(always)]
    unsafe fn initialize_free_list(
        this: *mut Self,
        segment: SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    ) -> FreelistHead<CppHeapPointerTableEntry, 536870912> {
        SegmentedTable::<CppHeapPointerTableEntry, 536870912>::initialize_free_list::<
            { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(this, segment)
    }
}

#[cfg(feature = "v8")]
impl InitializeFreeList<ExternalPointerTableEntry, 536870912> for SegmentedTable<ExternalPointerTableEntry, 536870912> {
    #[inline(always)]
    unsafe fn initialize_free_list(
        this: *mut Self,
        segment: SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    ) -> FreelistHead<ExternalPointerTableEntry, 536870912> {
        SegmentedTable::<ExternalPointerTableEntry, 536870912>::initialize_free_list::<
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(this, segment)
    }
}

#[cfg(feature = "v8")]
impl InitializeFreeList<TrustedPointerTableEntry, 67108864> for SegmentedTable<TrustedPointerTableEntry, 67108864> {
    #[inline(always)]
    unsafe fn initialize_free_list(
        this: *mut Self,
        segment: SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    ) -> FreelistHead<TrustedPointerTableEntry, 67108864> {
        SegmentedTable::<TrustedPointerTableEntry, 67108864>::initialize_free_list::<
            { SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT },
        >(this, segment)
    }
}

#[cfg(feature = "v8")]
impl InitializeFreeList<JSDispatchEntry, 536870912> for SegmentedTable<JSDispatchEntry, 536870912> {
    #[inline(always)]
    unsafe fn initialize_free_list(
        this: *mut Self,
        segment: SegmentedTableSegment<JSDispatchEntry, 536870912>,
    ) -> FreelistHead<JSDispatchEntry, 536870912> {
        SegmentedTable::<JSDispatchEntry, 536870912>::initialize_free_list_2::<
            { SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(this, segment)
    }
}

#[cfg(feature = "v8")]
impl InitializeFreeList<WasmCodePointerTableEntry, 134217728> for SegmentedTable<WasmCodePointerTableEntry, 134217728> {
    #[inline(always)]
    unsafe fn initialize_free_list(
        this: *mut Self,
        segment: SegmentedTableSegment<WasmCodePointerTableEntry, 134217728>,
    ) -> FreelistHead<WasmCodePointerTableEntry, 134217728> {
        SegmentedTable::<WasmCodePointerTableEntry, 134217728>::initialize_free_list_2::<
            { SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT },
        >(this, segment)
    }
}

impl SegmentedTableBase {
    /// Initializes the table by reserving the backing memory.
    #[cfg(feature = "v8")]
    pub unsafe fn initialize(
        this: *mut Self,
        reservation_size: usize,
        read_only_reservation_size: usize,
        wants_write_protection: bool,
    ) {
        check_null!((*this).vas, c"(vas_) == nullptr");
        check_null!((*this).base, c"(base_) == nullptr");
        let root_space = get_platform_virtual_address_space();
        const { assert!(Self::USE_CONTIGUOUS_MEMORY) };
        check!(
            is_aligned(reservation_size, VirtualAddressSpace::allocation_granularity(root_space)),
            c"IsAligned(reservation_size, root_space->allocation_granularity())"
        );
        check!(
            is_aligned(read_only_reservation_size, VirtualAddressSpace::allocation_granularity(root_space)),
            c"IsAligned(read_only_reservation_size, root_space->allocation_granularity())"
        );
        let mut pkey = optional::<i32>::new_2();
        if Self::USE_CONTIGUOUS_MEMORY && wants_write_protection && ThreadIsolation::enabled() {
            pkey = optional::<i32>::from_v(ThreadIsolation::pkey());
        }
        if ((**(root_space as *const *const VirtualAddressSpaceVtable)).can_allocate_subspaces)(root_space) {
            {
                rt::scoped!(
                    UniquePtrVirtualAddressSpace,
                    subspace = ((**(root_space as *const *const VirtualAddressSpaceVtable)).allocate_subspace)(
                        root_space,
                        VirtualAddressSpace::NO_HINT,
                        reservation_size,
                        Self::ALIGNMENT,
                        PagePermissions::ReadWrite as i32,
                        rt::same_bytes(pkey),
                        rt::same_bytes(optional::<SharedMemoryHandle>::from_nullopt_t(NULLOPT))
                    )
                );
                (*this).vas = UniquePtrVirtualAddressSpace::release(&raw mut subspace);
            }
        } else {
            // This may be required on old Windows versions that don't support
            // VirtualAlloc2, which is required for subspaces. In that case, just
            // use a fully-backed emulated subspace.
            check!(!pkey.to_bool(), c"!pkey");
            let reservation_base: usize = ((**(root_space as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
                root_space,
                VirtualAddressSpace::NO_HINT,
                reservation_size,
                Self::ALIGNMENT,
                PagePermissions::NoAccess as i32,
            );
            if reservation_base != 0 {
                let p = rt::operator_new(size_of::<EmulatedVirtualAddressSubspace>())
                    as *mut EmulatedVirtualAddressSubspace;
                EmulatedVirtualAddressSubspace::construct(
                    p,
                    root_space,
                    reservation_base,
                    reservation_size,
                    reservation_size,
                );
                (*this).vas = p as *mut VirtualAddressSpace;
            }
        }
        if (*this).vas.is_null() {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"SegmentedTable::InitializeTable (subspace allocation)".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).set_name)((*this).vas, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    *POINTER_TABLE_ADDRESS_SPACE_NAME.p(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        (*this).base = VirtualAddressSpace::base((*this).vas) as *mut rt::c_void;
        if read_only_reservation_size != 0 {
            (*this).read_only_reservation_size = read_only_reservation_size;
            check_le!(read_only_reservation_size, reservation_size, c"read_only_reservation_size <= reservation_size");
            let _cmp = cmp_eq_impl_i32_usize(0, read_only_reservation_size % Self::SEGMENT_SIZE);
            rt::check!(_cmp, v8_fatal, c"0 == read_only_reservation_size % kSegmentSize");
            let first_segment: usize = ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
                (*this).vas,
                VirtualAddressSpace::base((*this).vas),
                read_only_reservation_size,
                Self::ALIGNMENT,
                PagePermissions::Read as i32,
            );
            if first_segment != VirtualAddressSpace::base((*this).vas) {
                V8::fatal_process_out_of_memory(
                    std::ptr::null_mut::<Isolate>(),
                    c"SegmentedTableBase::Initialize (r/o segments allocation)".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let _cmp = cmp_eq_impl_u32(
                first_segment.wrapping_sub(VirtualAddressSpace::base((*this).vas)),
                Self::INTERNAL_READ_ONLY_SEGMENTS_OFFSET,
            );
            rt::check!(_cmp, v8_fatal, c"first_segment - vas_->base() == kInternalReadOnlySegmentsOffset");
        }
    }

    /// Deallocates all memory associated with this table.
    pub unsafe fn tear_down(this: *mut Self) {
        check!(Self::is_initialized(this), c"is_initialized()");
        if (*this).read_only_reservation_size != 0 {
            // Deallocate all read only segments.
            ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).free_pages)(
                (*this).vas,
                VirtualAddressSpace::base((*this).vas),
                (*this).read_only_reservation_size,
            );
        }
        (*this).base = std::ptr::null_mut::<rt::c_void>();
        if !(*this).vas.is_null() {
            ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).delete)((*this).vas);
        }
        (*this).vas = std::ptr::null_mut::<VirtualAddressSpace>();
    }

    /// Free the specified segment of this table.
    ///
    /// The memory of this segment will afterwards be inaccessible which is a
    /// requirement for sandbox security.
    pub unsafe fn free_table_segment(this: *mut Self, segment: SegmentedTableBaseSegmentBase) {
        let segment_start = VirtualAddressSpace::base((*this).vas).wrapping_add(segment.offset() as usize);
        ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).free_pages)(
            (*this).vas,
            segment_start,
            Self::SEGMENT_SIZE,
        );
    }

    /// Tries to allocate a segment from the table.
    #[cfg(feature = "v8")]
    pub unsafe fn try_allocate_segment(
        this: *mut Self,
    ) -> optional_2<SegmentedTableBaseSegmentBase, OptionalMoveBaseSegmentBase> {
        let start: usize = ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
            (*this).vas,
            VirtualAddressSpace::NO_HINT,
            Self::SEGMENT_SIZE,
            Self::SEGMENT_SIZE,
            PagePermissions::ReadWrite as i32,
        );
        if start == 0 {
            return optional_2::<SegmentedTableBaseSegmentBase, OptionalMoveBaseSegmentBase>::new();
        }
        let offset = start.wrapping_sub(VirtualAddressSpace::base((*this).vas)) as u32;
        let segment = SegmentedTableBaseSegmentBase::at(offset);
        optional_2::from_v_move(segment)
    }

    /// Allocates a read-only segment.
    pub unsafe fn allocate_read_only_segment(this: *mut Self) -> SegmentedTableBaseSegmentBase {
        // If this check fails during snapshot generation increase the read-only
        // reservation part of the table.
        check_lt_3!(
            (*this).read_only_segments_used as usize * Self::SEGMENT_SIZE,
            (*this).read_only_reservation_size,
            c"read_only_segments_used_ * kSegmentSize < read_only_reservation_size_"
        );
        let v = (*this).read_only_segments_used;
        (*this).read_only_segments_used = v.wrapping_add(1);
        SegmentedTableBaseSegmentBase::at(
            Self::INTERNAL_READ_ONLY_SEGMENTS_OFFSET.wrapping_add((Self::SEGMENT_SIZE as u32).wrapping_mul(v)),
        )
    }

    /// Resets the read-only segments. Doesn't actually free any of the pages.
    /// Returns the number of segments that were used.
    #[cfg(feature = "v8")]
    pub unsafe fn reset_read_only_segments(this: *mut Self) -> u32 {
        exchange::<u32, i32, i32>(&raw mut (*this).read_only_segments_used, 0)
    }

    pub unsafe fn unseal_read_only_segments(this: *mut Self) {
        check!(Self::is_initialized(this), c"is_initialized()");
        if (*this).read_only_reservation_size == 0 {
            return;
        }
        let success: bool = ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).set_page_permissions)(
            (*this).vas,
            VirtualAddressSpace::base((*this).vas),
            (*this).read_only_reservation_size,
            PagePermissions::ReadWrite as i32,
        );
        check!(success, c"success");
    }

    /// Helpers to toggle the first segment's permissions between Read (sealed)
    /// and ReadWrite (unsealed).
    pub unsafe fn seal_read_only_segments(this: *mut Self) {
        check!(Self::is_initialized(this), c"is_initialized()");
        if (*this).read_only_reservation_size == 0 {
            return;
        }
        let success: bool = ((**((*this).vas as *const *const VirtualAddressSpaceVtable)).set_page_permissions)(
            (*this).vas,
            VirtualAddressSpace::base((*this).vas),
            (*this).read_only_reservation_size,
            PagePermissions::Read as i32,
        );
        check!(success, c"success");
    }
}
