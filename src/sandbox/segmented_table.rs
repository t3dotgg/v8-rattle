// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/segmented-table-inl.h, src/sandbox/segmented-table.cc, src/sandbox/segmented-table.h

use std::marker::PhantomData;
use crate::include::v8_internal::KB;
use crate::include::v8_platform::{PagePermissions, VirtualAddressSpace};
use crate::lib::iterator::{prev, reverse_iterator};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalSegmentBase, OptionalSegmentedTableSegmentFreelistHead, PlatformSharedMemoryHandle, optional_2,
};
use crate::lib::string::string;
use crate::lib::utility::{PairSegmentedTableSegment, exchange};
use crate::src::base::emulated_virtual_address_subspace::EmulatedVirtualAddressSubspace;
use crate::src::base::logging::{check, check_eq_2, check_le, check_lt, check_null, v8_fatal};
use crate::src::base::macros::is_aligned;
use crate::src::common::code_memory_access::{NopRwxMemoryWriteScope, RwxMemoryWriteScope, ThreadIsolation};
use crate::src::common::globals::POINTER_TABLE_ADDRESS_SPACE_NAME;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_entity_table::InitializeFreeList;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::utils::allocation::get_platform_virtual_address_space;
use crate::src::wasm::wasm_code_pointer_table::WasmCodePointerTableEntry;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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
    pub base: Ptr<rt::c_void>,
    /// The virtual address space backing this table. This is used to manage the
    /// underlying OS pages, in particular to allocate and free the segments that
    /// make up the table.
    pub vas: Ptr<VirtualAddressSpace>,
    /// Used to keep track of actually used RO segments.
    pub read_only_segments_used: u32,
    /// Whether RO segments may contain entries from before a reset.
    pub read_only_segments_were_reset: bool,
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
            base: Ptr::null(),
            vas: Ptr::null(),
            read_only_segments_used: 0,
            read_only_segments_were_reset: false,
            read_only_reservation_size: 0,
        }
    }

    /// Returns true if this table has been initialized.
    #[inline]
    // DCHECK_IMPLIES(base, reinterpret_cast<Address>(base) == vas->base());
    pub unsafe fn is_initialized(&self) -> bool { !self.vas.is_null() }

    /// Returns the base address of this table.
    #[inline]
    // DCHECK(is_initialized());
    pub unsafe fn base(&self) -> usize { self.base.raw() as usize }

    /// Returns the number of read-only segments allocated and in-use.
    #[inline]
    pub unsafe fn read_only_segments_used(&self) -> u32 { self.read_only_segments_used }

    /// Returns whether newly allocated read-only segments can contain entries of
    /// an earlier use. Otherwise they are zero-filled, like all other segments.
    #[inline]
    pub unsafe fn read_only_segments_were_reset(&self) -> bool { self.read_only_segments_were_reset }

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsealReadOnlySegmentScope {
    pub table: Ptr<SegmentedTableBase>,
}

impl UnsealReadOnlySegmentScope {
    #[inline]
    pub unsafe fn new(table: Ptr<SegmentedTableBase>) -> Self {
        let this = Self { table };
        this.table.unseal_read_only_segments();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.table.seal_read_only_segments(); }
}

impl rt::Destroy for UnsealReadOnlySegmentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnsealReadOnlySegmentScope) { UnsealReadOnlySegmentScope::destroy(&*this) }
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
/// - void make_freelist_entry(uint32_t next_entry_index)
/// - uint32_t GetNextFreelistEntry()
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTable<Entry, const SIZE: usize> {
    pub base: SegmentedTableBase,
    pub _of: PhantomData<Entry>,
}

rt::derives!([Entry: Copy, const SIZE: usize] SegmentedTable<Entry, SIZE>, base: SegmentedTableBase);

impl SegmentedTable<CppHeapPointerTableEntry, 536870912> {
    pub const ENTRY_SIZE: i32 = size_of::<CppHeapPointerTableEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;

    /// Initialize a table segment with a freelist.
    ///
    /// Note that you don't need to call this function on segments allocated with
    /// `allocate_and_initialize_segment()` since those already get initialized.
    pub unsafe fn initialize_free_list(
        &self,
        segment: SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
    ) -> FreelistHead<CppHeapPointerTableEntry, 536870912> {
        let num_entries = Self::ENTRIES_PER_SEGMENT as u32;
        let first = segment.first_entry::<{ Self::ENTRIES_PER_SEGMENT }>();
        let last = segment.last_entry::<{ Self::ENTRIES_PER_SEGMENT }>();
        {
            rt::local!(WritableRange<CppHeapPointerTableEntry, 536870912>, mut write_range = self.get_writable_range::<NopRwxMemoryWriteScope>(segment));
            let it = write_range.begin::<{ Self::ENTRIES_PER_SEGMENT }>();
            while it.ne(write_range.end::<{ Self::ENTRIES_PER_SEGMENT }>()) {
                it.make_freelist_entry(if it.index() == last { 0 } else { it.index().wrapping_add(1) });
                it.inc();
            }
        }
        FreelistHead::with_next(first, num_entries)
    }
}

impl SegmentedTable<ExternalPointerTableEntry, 536870912> {
    pub const ENTRY_SIZE: i32 = size_of::<ExternalPointerTableEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;

    pub unsafe fn initialize_free_list(
        &self,
        segment: SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
    ) -> FreelistHead<ExternalPointerTableEntry, 536870912> {
        let num_entries = Self::ENTRIES_PER_SEGMENT as u32;
        let first = segment.first_entry::<{ Self::ENTRIES_PER_SEGMENT }>();
        let last = segment.last_entry::<{ Self::ENTRIES_PER_SEGMENT }>();
        {
            rt::local!(WritableRange<ExternalPointerTableEntry, 536870912>, mut write_range = self.get_writable_range::<NopRwxMemoryWriteScope>(segment));
            let it = write_range.begin::<{ Self::ENTRIES_PER_SEGMENT }>();
            while it.ne(write_range.end::<{ Self::ENTRIES_PER_SEGMENT }>()) {
                it.make_freelist_entry(if it.index() == last { 0 } else { it.index().wrapping_add(1) });
                it.inc();
            }
        }
        FreelistHead::with_next(first, num_entries)
    }
}

impl SegmentedTable<JSDispatchEntry, 536870912> {
    pub const ENTRY_SIZE: i32 = size_of::<JSDispatchEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;

    pub unsafe fn initialize_free_list(
        &self,
        segment: SegmentedTableSegment<JSDispatchEntry, 536870912>,
    ) -> FreelistHead<JSDispatchEntry, 536870912> {
        let num_entries = Self::ENTRIES_PER_SEGMENT as u32;
        let first = segment.first_entry::<{ Self::ENTRIES_PER_SEGMENT }>();
        let last = segment.last_entry::<{ Self::ENTRIES_PER_SEGMENT }>();
        {
            rt::object!(WritableRange<JSDispatchEntry, 536870912, RwxMemoryWriteScope>, mut write_range = self.get_writable_range::<RwxMemoryWriteScope>(segment));
            let it = write_range.begin::<{ Self::ENTRIES_PER_SEGMENT }>();
            while it.ne(write_range.end::<{ Self::ENTRIES_PER_SEGMENT }>()) {
                it.make_freelist_entry(if it.index() == last { 0 } else { it.index().wrapping_add(1) });
                it.inc();
            }
        }
        FreelistHead::with_next(first, num_entries)
    }
}

impl SegmentedTable<TrustedPointerTableEntry, 67108864> {
    pub const ENTRY_SIZE: i32 = size_of::<TrustedPointerTableEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;

    pub unsafe fn initialize_free_list(
        &self,
        segment: SegmentedTableSegment<TrustedPointerTableEntry, 67108864>,
    ) -> FreelistHead<TrustedPointerTableEntry, 67108864> {
        let num_entries = Self::ENTRIES_PER_SEGMENT as u32;
        let first = segment.first_entry::<{ Self::ENTRIES_PER_SEGMENT }>();
        let last = segment.last_entry::<{ Self::ENTRIES_PER_SEGMENT }>();
        {
            rt::local!(WritableRange<TrustedPointerTableEntry, 67108864>, mut write_range = self.get_writable_range::<NopRwxMemoryWriteScope>(segment));
            let it = write_range.begin::<{ Self::ENTRIES_PER_SEGMENT }>();
            while it.ne(write_range.end::<{ Self::ENTRIES_PER_SEGMENT }>()) {
                it.make_freelist_entry(if it.index() == last { 0 } else { it.index().wrapping_add(1) });
                it.inc();
            }
        }
        FreelistHead::with_next(first, num_entries)
    }
}

impl SegmentedTable<WasmCodePointerTableEntry, 134217728> {
    pub const ENTRY_SIZE: i32 = size_of::<WasmCodePointerTableEntry>() as i32;

    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTableBase::SEGMENT_SIZE / Self::ENTRY_SIZE as usize;

    pub unsafe fn initialize_free_list(
        &self,
        segment: SegmentedTableSegment<WasmCodePointerTableEntry, 134217728>,
    ) -> FreelistHead<WasmCodePointerTableEntry, 134217728> {
        let num_entries = Self::ENTRIES_PER_SEGMENT as u32;
        let first = segment.first_entry::<{ Self::ENTRIES_PER_SEGMENT }>();
        let last = segment.last_entry::<{ Self::ENTRIES_PER_SEGMENT }>();
        {
            rt::object!(WritableRange<WasmCodePointerTableEntry, 134217728, RwxMemoryWriteScope>, mut write_range = self.get_writable_range::<RwxMemoryWriteScope>(segment));
            let it = write_range.begin::<{ Self::ENTRIES_PER_SEGMENT }>();
            while it.ne(write_range.end::<{ Self::ENTRIES_PER_SEGMENT }>()) {
                it.make_freelist_entry(if it.index() == last { 0 } else { it.index().wrapping_add(1) });
                it.inc();
            }
        }
        FreelistHead::with_next(first, num_entries)
    }

    /// Allocate a new segment in this table.
    ///
    /// The segment is initialized with freelist entries.
    pub unsafe fn allocate_and_initialize_segment(&self) -> PairSegmentedTableSegment {
        let res = self.try_allocate_and_initialize_segment();
        if res.to_bool_2() {
            return *res.deref_mut();
        }
        V8::fatal_process_out_of_memory(
            Ptr::null(),
            c"SegmentedTable::AllocateAndInitializeSegment".p(),
            NO_OOM_DETAILS.p(),
        )
    }

    /// Same as above but fails if there is no space left.
    pub unsafe fn try_allocate_and_initialize_segment(&self) -> OptionalSegmentedTableSegmentFreelistHead {
        let segment_base = self.try_allocate_segment();
        if !segment_base.to_bool_2() {
            return OptionalSegmentedTableSegmentFreelistHead::new();
        }
        let segment = SegmentedTableSegment::<WasmCodePointerTableEntry, 134217728>::from(*segment_base.deref_mut());
        let freelist = self.initialize_free_list(segment);
        OptionalSegmentedTableSegmentFreelistHead::from_value(PairSegmentedTableSegment::with_u1(segment, freelist))
    }
}

impl<Entry: Copy, const SIZE: usize> SegmentedTable<Entry, SIZE> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTableBase::new(), _of: PhantomData } }

    /// Access the entry at the specified index.
    pub unsafe fn at_mut(&self, index: u32) -> Ptr<Entry> { Ptr::new(self.base() as *mut Entry).offset(index as isize) }

    pub unsafe fn at(&self, index: u32) -> Ptr<Entry> { Ptr::new(self.base() as *mut Entry).offset(index as isize) }

    /// Returns a range that can be used to perform multiple write operations
    /// on the given segment without switching write-protections continuously (if
    /// kIsWriteProtected is true).
    pub unsafe fn get_writable_range<T: Copy>(
        &self,
        ret: Ptr<WritableRange<Entry, SIZE, T>>,
        segment: SegmentedTableSegment<Entry, SIZE>,
    ) where
        T: New<i8>,
    {
        *ret.m() = WritableRange::<Entry, SIZE, T>::new(Ptr::new(self.base() as *mut Entry), segment);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableSegment<Entry, const SIZE: usize> {
    pub base: SegmentedTableBaseSegmentBase,
    pub _of: PhantomData<Entry>,
}

rt::derives!([Entry: Copy, const SIZE: usize] SegmentedTableSegment<Entry, SIZE>, base: SegmentedTableBaseSegmentBase);

impl<Entry: Copy, const SIZE: usize> SegmentedTableSegment<Entry, SIZE> {
    /// Returns the segment from the base class.
    #[inline]
    pub unsafe fn from(base: SegmentedTableBaseSegmentBase) -> Self { Self::from_segment_base(base) }

    /// Returns the index of the first entry in this segment.
    #[inline]
    pub unsafe fn first_entry<const N: usize>(self) -> u32 { self.number.wrapping_mul(N as u32) }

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
    pub base: Ptr<Entry>,
    pub segment: SegmentedTableSegment<Entry, SIZE>,
    pub index: u32,
}

impl<Entry: Copy, const SIZE: usize> WriteIterator<Entry, SIZE> {
    #[inline]
    // DCHECK_GE(index, segment.first_entry());
    // DCHECK_LE(index, segment.last_entry() + 1);
    pub unsafe fn new(base: Ptr<Entry>, segment: SegmentedTableSegment<Entry, SIZE>, index: u32) -> Self {
        Self { base, segment, index }
    }

    #[inline]
    pub unsafe fn index(self) -> u32 { self.index }

    #[inline]
    // DCHECK_GE(index, segment.first_entry());
    // DCHECK_LE(index, segment.last_entry());
    pub unsafe fn arrow(self) -> Ptr<Entry> { self.base.offset(self.index as isize) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        // DCHECK_LE(index, segment.last_entry());
        self.m().index = self.index.wrapping_add(1);
        self.p()
    }

    #[inline]
    pub unsafe fn dec(&self) -> Ptr<Self> {
        // DCHECK_GT(index, segment.first_entry());
        self.m().index = self.index.wrapping_sub(1);
        self.p()
    }

    #[inline]
    // DCHECK_EQ(segment, other.segment);
    pub unsafe fn ne(self, other: Self) -> bool { self.index != other.index }
}

impl WriteIterator<JSDispatchEntry, 536870912> {
    #[inline]
    // DCHECK_GE(index, segment.first_entry());
    // DCHECK_LE(index, segment.last_entry());
    pub unsafe fn deref(self) -> Ptr<JSDispatchEntry> { self.base.offset(self.index as isize) }
}

rt::leads!([Entry: Copy, const SIZE: usize] WriteIterator<Entry, SIZE> => Entry, |this| this.arrow());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReverseWriteIterator<Entry, const SIZE: usize> {
    pub base: reverse_iterator<WriteIterator<Entry, SIZE>>,
}

rt::derives!([Entry: Copy, const SIZE: usize] ReverseWriteIterator<Entry, SIZE>, base: reverse_iterator<WriteIterator<Entry, SIZE>>);

impl<Entry: Copy, const SIZE: usize> ReverseWriteIterator<Entry, SIZE> {
    #[inline]
    pub unsafe fn new(p1: WriteIterator<Entry, SIZE>) -> Self { Self { base: reverse_iterator::new(p1) } }

    #[inline]
    pub unsafe fn index(self) -> u32 { prev(self.base()).index() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableRange<Entry, const SIZE: usize, T = NopRwxMemoryWriteScope> {
    pub base: Ptr<Entry>,
    pub segment: SegmentedTableSegment<Entry, SIZE>,
    pub write_scope: T,
}

impl<Entry: Copy, const SIZE: usize> WritableRange<Entry, SIZE, RwxMemoryWriteScope> {
    #[inline]
    pub unsafe fn destroy(&self) { self.write_scope.destroy(); }
}

impl<Entry: Copy, const SIZE: usize, T: Copy> WritableRange<Entry, SIZE, T> {
    #[inline]
    pub unsafe fn new(base: Ptr<Entry>, segment: SegmentedTableSegment<Entry, SIZE>) -> Self
    where
        T: New<i8>,
    {
        Self { base, segment, write_scope: <T as New<i8>>::new(c"pointer table write".p()) }
    }

    #[inline]
    pub unsafe fn begin<const N: usize>(&self) -> WriteIterator<Entry, SIZE> {
        WriteIterator::new(self.base, self.segment, self.segment.first_entry::<N>())
    }

    #[inline]
    pub unsafe fn end<const N: usize>(&self) -> WriteIterator<Entry, SIZE> {
        WriteIterator::new(self.base, self.segment, self.segment.last_entry::<N>().wrapping_add(1))
    }

    #[inline]
    pub unsafe fn rbegin<const N: usize>(&self) -> ReverseWriteIterator<Entry, SIZE> {
        ReverseWriteIterator::new(self.end::<N>())
    }

    #[inline]
    pub unsafe fn rend<const N: usize>(&self) -> ReverseWriteIterator<Entry, SIZE> {
        ReverseWriteIterator::new(self.begin::<N>())
    }
}

impl<Entry: Copy, const SIZE: usize> rt::Destroy for WritableRange<Entry, SIZE, RwxMemoryWriteScope> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableRange<Entry, SIZE, RwxMemoryWriteScope>) {
        WritableRange::<Entry, SIZE, RwxMemoryWriteScope>::destroy(&*this)
    }
}

pub trait New<T>: Sized {
    unsafe fn new(comment: Ptr<T>) -> Self;
}

rt::forward!(SegmentedTable<CppHeapPointerTableEntry, 536870912> as InitializeFreeList<CppHeapPointerTableEntry, 536870912>: initialize_free_list(&self, segment: SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>) -> FreelistHead<CppHeapPointerTableEntry, 536870912> = Self::initialize_free_list);
rt::forward!(SegmentedTable<ExternalPointerTableEntry, 536870912> as InitializeFreeList<ExternalPointerTableEntry, 536870912>: initialize_free_list(&self, segment: SegmentedTableSegment<ExternalPointerTableEntry, 536870912>) -> FreelistHead<ExternalPointerTableEntry, 536870912> = Self::initialize_free_list);
rt::forward!(SegmentedTable<JSDispatchEntry, 536870912> as InitializeFreeList<JSDispatchEntry, 536870912>: initialize_free_list(&self, segment: SegmentedTableSegment<JSDispatchEntry, 536870912>) -> FreelistHead<JSDispatchEntry, 536870912> = Self::initialize_free_list);
rt::forward!(SegmentedTable<TrustedPointerTableEntry, 67108864> as InitializeFreeList<TrustedPointerTableEntry, 67108864>: initialize_free_list(&self, segment: SegmentedTableSegment<TrustedPointerTableEntry, 67108864>) -> FreelistHead<TrustedPointerTableEntry, 67108864> = Self::initialize_free_list);

impl SegmentedTableBase {
    #[cfg(not(feature = "libv8.so"))]
    /// Initializes the table by reserving the backing memory.
    pub unsafe fn initialize(
        &self,
        reservation_size: usize,
        read_only_reservation_size: usize,
        wants_write_protection: bool,
    ) {
        check_null!(self.vas, c"(vas_) == nullptr");
        check_null!(self.base, c"(base_) == nullptr");
        let root_space = get_platform_virtual_address_space();
        const { assert!(Self::USE_CONTIGUOUS_MEMORY) };
        check!(
            is_aligned(reservation_size, root_space.allocation_granularity()),
            c"IsAligned(reservation_size, root_space->allocation_granularity())"
        );
        check!(
            is_aligned(read_only_reservation_size, root_space.allocation_granularity()),
            c"IsAligned(read_only_reservation_size, root_space->allocation_granularity())"
        );
        let mut pkey = optional_2::<i32>::new();
        if Self::USE_CONTIGUOUS_MEMORY && wants_write_protection && ThreadIsolation::enabled() {
            pkey = optional_2::from_value(ThreadIsolation::pkey());
        }
        if root_space.can_allocate_subspaces() {
            rt::scoped!(unique_ptr<VirtualAddressSpace, default_delete<VirtualAddressSpace>>, subspace = root_space.allocate_subspace(VirtualAddressSpace::NO_HINT, reservation_size, Self::ALIGNMENT, PagePermissions::ReadWrite, pkey, PlatformSharedMemoryHandle::from_nullopt_t(NULLOPT)));
            self.m().vas = subspace.release();
        } else {
            // This may be required on old Windows versions that don't support
            // VirtualAlloc2, which is required for subspaces. In that case, just
            // use a fully-backed emulated subspace.
            check!(!pkey.to_bool(), c"!pkey");
            let reservation_base = root_space.allocate_pages(
                VirtualAddressSpace::NO_HINT,
                reservation_size,
                Self::ALIGNMENT,
                PagePermissions::NoAccess,
            );
            if reservation_base != 0 {
                let p = rt::operator_new(size_of::<EmulatedVirtualAddressSubspace>())
                    .cast::<EmulatedVirtualAddressSubspace>();
                p.construct(root_space, reservation_base, reservation_size, reservation_size);
                self.m().vas = p.cast();
            }
        }
        if self.vas.is_null() {
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"SegmentedTable::InitializeTable (subspace allocation)".p(),
                NO_OOM_DETAILS.p(),
            );
        }
        self.vas.dyn_set_name(Ptr::to(
            &mut rt::scoped(string::with_value(*POINTER_TABLE_ADDRESS_SPACE_NAME.p(), rt::zeroed!(allocator<i8>))).0,
        ));
        self.m().base = Ptr::new(self.vas.base() as *mut rt::c_void);
        if read_only_reservation_size != 0 {
            self.m().read_only_reservation_size = read_only_reservation_size;
            check_le!(read_only_reservation_size, reservation_size, c"read_only_reservation_size <= reservation_size");
            check_eq_2!(
                0,
                read_only_reservation_size % Self::SEGMENT_SIZE,
                c"0 == read_only_reservation_size % kSegmentSize"
            );
            let first_segment = self.vas.allocate_pages(
                self.vas.base(),
                read_only_reservation_size,
                Self::ALIGNMENT,
                PagePermissions::Read,
            );
            if first_segment != self.vas.base() {
                V8::fatal_process_out_of_memory(
                    Ptr::null(),
                    c"SegmentedTableBase::Initialize (r/o segments allocation)".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let _cmp = first_segment.wrapping_sub(self.vas.base()) == Self::INTERNAL_READ_ONLY_SEGMENTS_OFFSET as usize;
            rt::check!(_cmp, v8_fatal, c"first_segment - vas_->base() == kInternalReadOnlySegmentsOffset");
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Deallocates all memory associated with this table.
    pub unsafe fn tear_down(&self) {
        check!(self.is_initialized(), c"is_initialized()");
        if self.read_only_reservation_size != 0 {
            // Deallocate all read only segments.
            self.vas.free_pages(self.vas.base(), self.read_only_reservation_size);
        }
        self.m().base = Ptr::null();
        if !self.vas.is_null() {
            self.vas.delete();
        }
        self.m().vas = Ptr::null();
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Free the specified segment of this table.
    ///
    /// The memory of this segment will afterwards be inaccessible which is a
    /// requirement for sandbox security.
    pub unsafe fn free_table_segment(&self, segment: SegmentedTableBaseSegmentBase) {
        let segment_start = self.vas.base().wrapping_add(segment.offset() as usize);
        self.vas.free_pages(segment_start, Self::SEGMENT_SIZE);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Tries to allocate a segment from the table. Its memory is zero-filled.
    pub unsafe fn try_allocate_segment(&self) -> OptionalSegmentBase {
        let start = self.vas.allocate_pages(
            VirtualAddressSpace::NO_HINT,
            Self::SEGMENT_SIZE,
            Self::SEGMENT_SIZE,
            PagePermissions::ReadWrite,
        );
        if start == 0 {
            return OptionalSegmentBase::new();
        }
        let offset = start.wrapping_sub(self.vas.base()) as u32;
        let segment = SegmentedTableBaseSegmentBase::at(offset);
        rt::dcheck!(
            !(Self::USE_CONTIGUOUS_MEMORY && self.read_only_reservation_size != 0)
                || segment.number() as usize >= self.read_only_reservation_size / Self::SEGMENT_SIZE
        );
        OptionalSegmentBase::from_value(segment)
    }

    /// Allocates a read-only segment.
    pub unsafe fn allocate_read_only_segment(&self) -> SegmentedTableBaseSegmentBase {
        // If this check fails during snapshot generation increase the read-only
        // reservation part of the table.
        check_lt!(
            self.read_only_segments_used as usize * Self::SEGMENT_SIZE,
            self.read_only_reservation_size,
            c"read_only_segments_used_ * kSegmentSize < read_only_reservation_size_"
        );
        let v = self.read_only_segments_used;
        self.m().read_only_segments_used = v.wrapping_add(1);
        SegmentedTableBaseSegmentBase::at(
            Self::INTERNAL_READ_ONLY_SEGMENTS_OFFSET.wrapping_add((Self::SEGMENT_SIZE as u32).wrapping_mul(v)),
        )
    }

    /// Resets the read-only segments. Doesn't actually free any of the pages.
    /// Returns the number of segments that were used.
    pub unsafe fn reset_read_only_segments(&self) -> u32 {
        self.m().read_only_segments_were_reset = true;
        exchange(self.read_only_segments_used.p(), 0)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn unseal_read_only_segments(&self) {
        check!(self.is_initialized(), c"is_initialized()");
        if self.read_only_reservation_size == 0 {
            return;
        }
        let success =
            self.vas.set_page_permissions(self.vas.base(), self.read_only_reservation_size, PagePermissions::ReadWrite);
        check!(success, c"success");
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Helpers to toggle the first segment's permissions between Read (sealed)
    /// and ReadWrite (unsealed).
    pub unsafe fn seal_read_only_segments(&self) {
        check!(self.is_initialized(), c"is_initialized()");
        if self.read_only_reservation_size == 0 {
            return;
        }
        let success =
            self.vas.set_page_permissions(self.vas.base(), self.read_only_reservation_size, PagePermissions::Read);
        check!(success, c"success");
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/sandbox/segmented_table.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
