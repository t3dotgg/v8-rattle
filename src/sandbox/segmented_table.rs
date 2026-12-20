// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/segmented-table-inl.h, src/sandbox/segmented-table.cc, src/sandbox/segmented-table.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_internal::KB;
use crate::include::v8_platform::{PagePermissions, VirtualAddressSpace};
use crate::lib::iterator::{Arrow_2, Ne, prev, reverse_iterator};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseTrue, OptionalSegmentBase, OptionalSegmentedTableSegmentFreelistHead_5,
    PlatformSharedMemoryHandle, __optional_copy_base, optional, optional_2,
};
use crate::lib::string::string;
use crate::lib::utility::{PairSegmentedTableSegment_5, exchange, pair};
use crate::src::base::emulated_virtual_address_subspace::EmulatedVirtualAddressSubspace;
use crate::src::base::flags::Eq;
use crate::src::base::iterator::Dec;
use crate::src::base::logging::{check, check_le, check_lt_3, check_null, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::base::macros::is_aligned;
use crate::src::base::small_map::Inc;
use crate::src::common::code_memory_access::{NopRwxMemoryWriteScope, RwxMemoryWriteScope, ThreadIsolation};
use crate::src::common::globals::POINTER_TABLE_ADDRESS_SPACE_NAME;
use crate::src::copies::base::logging::cmp_eq_impl_usize;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_entity_table::InitializeFreeList;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::utils::allocation::get_platform_virtual_address_space;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::Deref;
use rt::offset_of;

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
        Self { base: ptr::null_mut(), vas: ptr::null_mut(), read_only_segments_used: 0, read_only_reservation_size: 0 }
    }

    /// Returns true if this table has been initialized.
    #[inline]
    // DCHECK_IMPLIES(base, reinterpret_cast<Address>(base) == vas->base());
    pub unsafe fn is_initialized(this: *const Self) -> bool { !(*this).vas.is_null() }

    /// Returns the base address of this table.
    #[inline]
    // DCHECK(is_initialized());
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
        // DCHECK(is_aligned(offset, SEGMENT_SIZE));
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

rt::forward!(SegmentedTableBaseSegmentBase as Eq<SegmentedTableBaseSegmentBase>: eq(this: Self, other: Self) -> bool = Self::eq);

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
    pub _of: PhantomData<Entry>,
}

impl SegmentedTable<CppHeapPointerTableEntry, 536870912> {
    pub const ENTRY_SIZE: i32 = size_of::<CppHeapPointerTableEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;
}

impl SegmentedTable<ExternalPointerTableEntry, 536870912> {
    pub const ENTRY_SIZE: i32 = size_of::<ExternalPointerTableEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;
}

impl SegmentedTable<JSDispatchEntry, 536870912> {
    pub const ENTRY_SIZE: i32 = size_of::<JSDispatchEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;
}

impl SegmentedTable<TrustedPointerTableEntry, 67108864> {
    pub const ENTRY_SIZE: i32 = size_of::<TrustedPointerTableEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;
}

impl SegmentedTable<WasmCodePointerTableEntry, 134217728> {
    pub const ENTRY_SIZE: i32 = size_of::<WasmCodePointerTableEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;

    /// Allocate a new segment in this table.
    ///
    /// The segment is initialized with freelist entries.
    pub unsafe fn allocate_and_initialize_segment(this: *mut Self) -> PairSegmentedTableSegment_5 {
        let mut res = Self::try_allocate_and_initialize_segment(this);
        if res.to_bool_2() {
            return *OptionalSegmentedTableSegmentFreelistHead_5::deref_mut(&raw mut res);
        }
        V8::fatal_process_out_of_memory(
            ptr::null_mut(),
            c"SegmentedTable::AllocateAndInitializeSegment".as_ptr(),
            NO_OOM_DETAILS.p(),
        )
    }
}

impl<Entry: Copy, const SIZE: usize> SegmentedTable<Entry, SIZE> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTableBase::new(), _of: PhantomData } }

    /// Access the entry at the specified index.
    pub unsafe fn at_mut(this: *mut Self, index: u32) -> *mut Entry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut Entry).offset(index as isize)
    }

    pub unsafe fn at(this: *const Self, index: u32) -> *const Entry {
        (SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut Entry).offset(index as isize)
    }

    /// Returns a range that can be used to perform multiple write operations
    /// on the given segment without switching write-protections continuously (if
    /// kIsWriteProtected is true).
    pub unsafe fn get_writable_range<T: Copy>(
        ret: *mut WritableRange<Entry, SIZE, T>,
        this: *mut Self,
        segment: SegmentedTableSegment<Entry, SIZE>,
    ) where
        T: New,
    {
        *ret = WritableRange::<Entry, SIZE, T>::new(
            SegmentedTableBase::base(this as *const SegmentedTableBase) as *mut Entry,
            segment,
        );
    }

    /// Initialize a table segment with a freelist.
    ///
    /// Note that you don't need to call this function on segments allocated with
    /// `allocate_and_initialize_segment()` since those already get initialized.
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
            let mut write_range = rt::room::<WritableRange<Entry, SIZE>>();
            Self::get_writable_range(&raw mut write_range, this, segment);
            let mut it = WritableRange::begin::<N>(&raw const write_range);
            while it.ne(WritableRange::end::<N>(&raw const write_range)) {
                <Entry as MakeFreelistEntry>::make_freelist_entry(
                    it.arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                WriteIterator::inc(&raw mut it);
            }
        }
        FreelistHead::with_next(first, num_entries)
    }

    pub unsafe fn initialize_free_list_2<const N: usize>(
        this: *mut Self,
        segment: SegmentedTableSegment<Entry, SIZE>,
    ) -> FreelistHead<Entry, SIZE>
    where
        Entry: MakeFreelistEntry_2,
    {
        let num_entries = N as u32;
        let first = segment.first_entry::<N>();
        let last = segment.last_entry::<N>();
        {
            let mut write_range = rt::room::<WritableRange<Entry, SIZE, RwxMemoryWriteScope>>();
            Self::get_writable_range(&raw mut write_range, this, segment);
            let _write_range = rt::guard(&raw mut write_range);
            let mut it = WritableRange::begin::<N>(&raw const write_range);
            while it.ne(WritableRange::end::<N>(&raw const write_range)) {
                <Entry as MakeFreelistEntry_2>::make_freelist_entry(
                    it.arrow(),
                    if it.index() == last { 0 } else { it.index().wrapping_add(1) },
                );
                WriteIterator::inc(&raw mut it);
            }
        }
        FreelistHead::with_next(first, num_entries)
    }

    /// Same as above but fails if there is no space left.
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
        if !segment_base.to_bool_2() {
            return optional_2::new();
        }
        let segment =
            SegmentedTableSegment::<Entry, SIZE>::from(*OptionalSegmentBase::deref_mut(&raw mut segment_base));
        let freelist = <Self as InitializeFreeList<Entry, SIZE>>::initialize_free_list(this, segment);
        optional_2::<
            pair<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>,
            OptionalMoveBaseTrue<
                pair<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>,
                __optional_copy_base<pair<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>>,
            >,
        >::from_value(pair::with_u1(segment, freelist))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableSegment<Entry, const SIZE: usize> {
    pub base: SegmentedTableBaseSegmentBase,
    pub _of: PhantomData<Entry>,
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
        Self { base: SegmentedTableBaseSegmentBase::new(number), _of: PhantomData }
    }

    /// Create from untyped base class.
    #[inline]
    pub unsafe fn from_segment_base(base: SegmentedTableBaseSegmentBase) -> Self {
        Self { base: SegmentedTableBaseSegmentBase::new(base.number()), _of: PhantomData }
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
    pub _of: PhantomData<Entry>,
}

impl<Entry: Copy, const SIZE: usize> FreelistHead<Entry, SIZE> {
    #[inline]
    pub unsafe fn new() -> Self { Self { next: 0, length: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn with_next(next: u32, length: u32) -> Self { Self { next, length, _of: PhantomData } }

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
    // DCHECK_GE(index, segment.first_entry());
    // DCHECK_LE(index, segment.last_entry() + 1);
    pub unsafe fn new(base: *mut Entry, segment: SegmentedTableSegment<Entry, SIZE>, index: u32) -> Self {
        Self { base, segment, index }
    }

    #[inline]
    pub unsafe fn index(self) -> u32 { self.index }

    #[inline]
    // DCHECK_GE(index, segment.first_entry());
    // DCHECK_LE(index, segment.last_entry());
    pub unsafe fn arrow(self) -> *mut Entry { self.base.offset(self.index as isize) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        // DCHECK_LE(index, segment.last_entry());
        (*this).index = (*this).index.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dec(this: *mut Self) -> *mut Self {
        // DCHECK_GT(index, segment.first_entry());
        (*this).index = (*this).index.wrapping_sub(1);
        this
    }

    #[inline]
    // DCHECK_EQ(segment, other.segment);
    pub unsafe fn ne(self, other: Self) -> bool { self.index != other.index }
}

impl WriteIterator<JSDispatchEntry, 536870912> {
    #[inline]
    // DCHECK_GE(index, segment.first_entry());
    // DCHECK_LE(index, segment.last_entry());
    pub unsafe fn deref(self) -> *mut JSDispatchEntry { self.base.offset(self.index as isize) }
}

impl<Entry: Copy, const SIZE: usize> Arrow_2<*mut Entry> for WriteIterator<Entry, SIZE> {
    #[inline(always)]
    unsafe fn arrow(this: Self) -> *mut Entry { WriteIterator::<Entry, SIZE>::arrow(this) }
}

rt::forward!(WriteIterator<JSDispatchEntry, 536870912> as Deref<*mut JSDispatchEntry, 0>: deref(this: Self) -> *mut JSDispatchEntry = Self::deref);

impl<Entry: Copy, const SIZE: usize> Inc for WriteIterator<Entry, SIZE> {
    #[inline(always)]
    unsafe fn inc(this: *mut Self) -> *mut Self { WriteIterator::<Entry, SIZE>::inc(this) }
}

impl<Entry: Copy, const SIZE: usize> Dec for WriteIterator<Entry, SIZE> {
    #[inline(always)]
    unsafe fn dec(this: *mut Self) -> *mut Self { WriteIterator::<Entry, SIZE>::dec(this) }
}

impl<Entry: Copy, const SIZE: usize> Ne for WriteIterator<Entry, SIZE> {
    #[inline(always)]
    unsafe fn ne(this: Self, other: Self) -> bool { WriteIterator::<Entry, SIZE>::ne(this, other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReverseWriteIterator<Entry, const SIZE: usize> {
    pub base: reverse_iterator<WriteIterator<Entry, SIZE>>,
}

impl<Entry: Copy, const SIZE: usize> ReverseWriteIterator<Entry, SIZE> {
    #[inline]
    pub unsafe fn new(p1: WriteIterator<Entry, SIZE>) -> Self { Self { base: reverse_iterator::new(p1) } }

    #[inline]
    pub unsafe fn index(self) -> u32 { prev(self.base.base()).index() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableRange<Entry, const SIZE: usize, T = NopRwxMemoryWriteScope> {
    pub base: *mut Entry,
    pub segment: SegmentedTableSegment<Entry, SIZE>,
    pub write_scope: T,
}

impl<Entry: Copy, const SIZE: usize> WritableRange<Entry, SIZE, RwxMemoryWriteScope> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RwxMemoryWriteScope::destroy(&raw mut (*this).write_scope); }
}

impl<Entry: Copy, const SIZE: usize, T: Copy> WritableRange<Entry, SIZE, T> {
    #[inline]
    pub unsafe fn new(base: *mut Entry, segment: SegmentedTableSegment<Entry, SIZE>) -> Self
    where
        T: New,
    {
        Self { base, segment, write_scope: <T as New>::new(c"pointer table write".as_ptr()) }
    }

    #[inline]
    pub unsafe fn begin<const N: usize>(this: *const Self) -> WriteIterator<Entry, SIZE> {
        WriteIterator::new((*this).base, (*this).segment, (*this).segment.first_entry::<N>())
    }

    #[inline]
    pub unsafe fn end<const N: usize>(this: *const Self) -> WriteIterator<Entry, SIZE> {
        WriteIterator::new((*this).base, (*this).segment, (*this).segment.last_entry::<N>().wrapping_add(1))
    }

    #[inline]
    pub unsafe fn rbegin<const N: usize>(this: *const Self) -> ReverseWriteIterator<Entry, SIZE> {
        ReverseWriteIterator::new(Self::end::<N>(this))
    }

    #[inline]
    pub unsafe fn rend<const N: usize>(this: *const Self) -> ReverseWriteIterator<Entry, SIZE> {
        ReverseWriteIterator::new(Self::begin::<N>(this))
    }
}

impl<Entry: Copy, const SIZE: usize> rt::Destroy for WritableRange<Entry, SIZE, RwxMemoryWriteScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableRange<Entry, SIZE, RwxMemoryWriteScope>) { WritableRange::destroy(this) }
}

pub trait New: Sized {
    unsafe fn new(comment: *const i8) -> Self;
}

pub trait MakeFreelistEntry: Sized {
    unsafe fn make_freelist_entry(this: *mut Self, next_entry_index: u32);
}

pub trait MakeFreelistEntry_2: Sized {
    unsafe fn make_freelist_entry(this: *mut Self, next_entry_index: u32);
}

rt::forward!(SegmentedTable<CppHeapPointerTableEntry, 536870912> as InitializeFreeList<CppHeapPointerTableEntry, 536870912>: initialize_free_list(this: *mut Self, segment: SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>) -> FreelistHead<CppHeapPointerTableEntry, 536870912> = Self::initialize_free_list::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>);
rt::forward!(SegmentedTable<ExternalPointerTableEntry, 536870912> as InitializeFreeList<ExternalPointerTableEntry, 536870912>: initialize_free_list(this: *mut Self, segment: SegmentedTableSegment<ExternalPointerTableEntry, 536870912>) -> FreelistHead<ExternalPointerTableEntry, 536870912> = Self::initialize_free_list::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>);
rt::forward!(SegmentedTable<TrustedPointerTableEntry, 67108864> as InitializeFreeList<TrustedPointerTableEntry, 67108864>: initialize_free_list(this: *mut Self, segment: SegmentedTableSegment<TrustedPointerTableEntry, 67108864>) -> FreelistHead<TrustedPointerTableEntry, 67108864> = Self::initialize_free_list::<{ SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT }>);
rt::forward!(SegmentedTable<JSDispatchEntry, 536870912> as InitializeFreeList<JSDispatchEntry, 536870912>: initialize_free_list(this: *mut Self, segment: SegmentedTableSegment<JSDispatchEntry, 536870912>) -> FreelistHead<JSDispatchEntry, 536870912> = Self::initialize_free_list_2::<{ SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT }>);
rt::forward!(SegmentedTable<WasmCodePointerTableEntry, 134217728> as InitializeFreeList<WasmCodePointerTableEntry, 134217728>: initialize_free_list(this: *mut Self, segment: SegmentedTableSegment<WasmCodePointerTableEntry, 134217728>) -> FreelistHead<WasmCodePointerTableEntry, 134217728> = Self::initialize_free_list_2::<{ SegmentedTable::<WasmCodePointerTableEntry, 134217728>::ENTRIES_PER_SEGMENT }>);

impl SegmentedTableBase {
    #[cfg(not(feature = "libv8.so"))]
    /// Initializes the table by reserving the backing memory.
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
            pkey = optional::from_value(ThreadIsolation::pkey());
        }
        if VirtualAddressSpace::can_allocate_subspaces(root_space) {
            {
                rt::scoped!(unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>, subspace = VirtualAddressSpace::allocate_subspace(root_space, VirtualAddressSpace::NO_HINT, reservation_size, Self::ALIGNMENT, PagePermissions::ReadWrite, pkey, PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)));
                (*this).vas = unique_ptr::release(&raw mut subspace);
            }
        } else {
            // This may be required on old Windows versions that don't support
            // VirtualAlloc2, which is required for subspaces. In that case, just
            // use a fully-backed emulated subspace.
            check!(!pkey.to_bool(), c"!pkey");
            let reservation_base = VirtualAddressSpace::allocate_pages(
                root_space,
                VirtualAddressSpace::NO_HINT,
                reservation_size,
                Self::ALIGNMENT,
                PagePermissions::NoAccess,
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
                ptr::null_mut(),
                c"SegmentedTable::InitializeTable (subspace allocation)".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        VirtualAddressSpace::dyn_set_name(
            (*this).vas,
            &rt::scoped(string::with_value(*POINTER_TABLE_ADDRESS_SPACE_NAME.p(), rt::zeroed!(allocator<i8>))).0,
        );
        (*this).base = VirtualAddressSpace::base((*this).vas) as *mut rt::c_void;
        if read_only_reservation_size != 0 {
            (*this).read_only_reservation_size = read_only_reservation_size;
            check_le!(read_only_reservation_size, reservation_size, c"read_only_reservation_size <= reservation_size");
            let _cmp = cmp_eq_impl_i32_usize(0, read_only_reservation_size % Self::SEGMENT_SIZE);
            rt::check!(_cmp, v8_fatal, c"0 == read_only_reservation_size % kSegmentSize");
            let first_segment = VirtualAddressSpace::allocate_pages(
                (*this).vas,
                VirtualAddressSpace::base((*this).vas),
                read_only_reservation_size,
                Self::ALIGNMENT,
                PagePermissions::Read,
            );
            if first_segment != VirtualAddressSpace::base((*this).vas) {
                V8::fatal_process_out_of_memory(
                    ptr::null_mut(),
                    c"SegmentedTableBase::Initialize (r/o segments allocation)".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let _cmp = cmp_eq_impl_usize(
                first_segment.wrapping_sub(VirtualAddressSpace::base((*this).vas)),
                Self::INTERNAL_READ_ONLY_SEGMENTS_OFFSET,
            );
            rt::check!(_cmp, v8_fatal, c"first_segment - vas_->base() == kInternalReadOnlySegmentsOffset");
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Deallocates all memory associated with this table.
    pub unsafe fn tear_down(this: *mut Self) {
        check!(Self::is_initialized(this), c"is_initialized()");
        if (*this).read_only_reservation_size != 0 {
            // Deallocate all read only segments.
            VirtualAddressSpace::free_pages(
                (*this).vas,
                VirtualAddressSpace::base((*this).vas),
                (*this).read_only_reservation_size,
            );
        }
        (*this).base = ptr::null_mut();
        if !(*this).vas.is_null() {
            VirtualAddressSpace::delete((*this).vas);
        }
        (*this).vas = ptr::null_mut();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Free the specified segment of this table.
    ///
    /// The memory of this segment will afterwards be inaccessible which is a
    /// requirement for sandbox security.
    pub unsafe fn free_table_segment(this: *mut Self, segment: SegmentedTableBaseSegmentBase) {
        let segment_start = VirtualAddressSpace::base((*this).vas).wrapping_add(segment.offset() as usize);
        VirtualAddressSpace::free_pages((*this).vas, segment_start, Self::SEGMENT_SIZE);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Tries to allocate a segment from the table.
    pub unsafe fn try_allocate_segment(this: *mut Self) -> OptionalSegmentBase {
        let start = VirtualAddressSpace::allocate_pages(
            (*this).vas,
            VirtualAddressSpace::NO_HINT,
            Self::SEGMENT_SIZE,
            Self::SEGMENT_SIZE,
            PagePermissions::ReadWrite,
        );
        if start == 0 {
            return OptionalSegmentBase::new();
        }
        let offset = start.wrapping_sub(VirtualAddressSpace::base((*this).vas)) as u32;
        let segment = SegmentedTableBaseSegmentBase::at(offset);
        rt::dcheck!(
            !(Self::USE_CONTIGUOUS_MEMORY && (*this).read_only_reservation_size != 0)
                || segment.number() as usize >= (*this).read_only_reservation_size / Self::SEGMENT_SIZE
        );
        OptionalSegmentBase::from_value(segment)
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
    pub unsafe fn reset_read_only_segments(this: *mut Self) -> u32 {
        exchange(&raw mut (*this).read_only_segments_used, 0)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn unseal_read_only_segments(this: *mut Self) {
        check!(Self::is_initialized(this), c"is_initialized()");
        if (*this).read_only_reservation_size == 0 {
            return;
        }
        let success = VirtualAddressSpace::set_page_permissions(
            (*this).vas,
            VirtualAddressSpace::base((*this).vas),
            (*this).read_only_reservation_size,
            PagePermissions::ReadWrite,
        );
        check!(success, c"success");
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Helpers to toggle the first segment's permissions between Read (sealed)
    /// and ReadWrite (unsealed).
    pub unsafe fn seal_read_only_segments(this: *mut Self) {
        check!(Self::is_initialized(this), c"is_initialized()");
        if (*this).read_only_reservation_size == 0 {
            return;
        }
        let success = VirtualAddressSpace::set_page_permissions(
            (*this).vas,
            VirtualAddressSpace::base((*this).vas),
            (*this).read_only_reservation_size,
            PagePermissions::Read,
        );
        check!(success, c"success");
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/sandbox/segmented_table.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
