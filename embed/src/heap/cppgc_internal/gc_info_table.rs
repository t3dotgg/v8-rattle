// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/gc-info-table.cc, src/heap/cppgc-internal/gc-info-table.h
// What libv8.so has in another form than src/heap/cppgc_internal/gc_info_table.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorPermission, PageAllocatorVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base, atomic};
use crate::lib::memory::allocator;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_334_VALUE_2, SOURCE_LOCATION_IMPL_644_VALUE_2, source_location};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_2, check_eq, check_ge, check_gt, v8_fatal};
use crate::src::base::macros::round_up_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::base::lazy_instance::LeakyObjectGCInfoTable;
use crate::src::heap::cppgc_internal::platform::{FatalOutOfMemoryHandler, get_global_oom_handler};
use std::ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTable {
    pub page_allocator: Ptr<PageAllocator>,
    pub oom_handler: Ptr<FatalOutOfMemoryHandler>,
    /// Holds the per-class GCInfo descriptors; each HeapObjectHeader keeps an
    /// index into this table.
    pub table: Ptr<GCInfo>,
    pub read_only_table_end: Ptr<u8>,
    /// Current index used when requiring a new GCInfo object.
    pub current_index: u16,
    /// The limit (exclusive) of the currently allocated table.
    pub limit: u16,
    pub table_mutex: Mutex,
}

impl GCInfoTable {
    /// At maximum |MAX_INDEX - 1| indices are supported.
    ///
    /// We assume that 14 bits are enough to represent all possible types.
    ///
    /// For Blink during telemetry runs, we see about 1,000 different types;
    /// looking at the output of the Oilpan GC clang plugin, there appear to be at
    /// most about 6,000 types. Thus 14 bits should be more than twice as many bits
    /// as we will ever need. Different contexts may require adjusting this limit.
    pub const MAX_INDEX: u16 = 1 << 14;

    /// Minimum index returned. Values smaller |MIN_INDEX| may be used as
    /// sentinels.
    pub const MIN_INDEX: u16 = 1;
}

pub static MIN_INDEX_STATIC: rt::Const<u16> = rt::Const::new(GCInfoTable::MIN_INDEX);

impl GCInfoTable {
    /// (Light) experimentation suggests that Blink doesn't need more than this
    /// while handling content on popular web properties.
    pub const INITIAL_WANTED_LIMIT: u16 = 512;

    #[inline]
    pub unsafe fn gc_info_from_index(&self, index: u16) -> Ptr<GCInfo> { self.table.offset(index as isize) }

    #[inline]
    pub unsafe fn number_of_gc_infos(&self) -> u16 { self.current_index }

    #[inline]
    pub unsafe fn limit_for_testing(&self) -> u16 { self.limit }

    #[inline]
    pub unsafe fn table_slot_for_testing(&self, index: u16) -> Ptr<GCInfo> { self.table.offset(index as isize) }

    #[inline]
    pub unsafe fn allocator(&self) -> Ptr<PageAllocator> { self.page_allocator }
}

impl GlobalGCInfoTable {
    /// Accessors for the singleton table.
    #[inline]
    pub unsafe fn get_mutable() -> Ptr<GCInfoTable> { *GLOBAL_TABLE.p() }

    #[inline]
    pub unsafe fn get() -> Ptr<GCInfoTable> { *GLOBAL_TABLE.p() }

    #[inline]
    pub unsafe fn gc_info_from_index(index: u16) -> Ptr<GCInfo> { Self::get().gc_info_from_index(index) }
}

/// GCInfoTable::table, the table which holds GCInfos, is maintained as a
/// contiguous array reserved upfront. Subparts of the array are (re-)committed
/// as read/write or read-only in OS pages, whose size is a power of 2. To avoid
/// having GCInfos that cross the boundaries between these subparts we force the
/// size of GCInfo to be a power of 2 as well.
pub const ENTRY_SIZE: usize = size_of::<GCInfo>();

const _: () =
    assert!(ENTRY_SIZE > 0 && (ENTRY_SIZE & (ENTRY_SIZE - 1)) == 0, "GCInfoTable entries size must be power of two");

pub static GLOBAL_TABLE: rt::Global<Ptr<GCInfoTable>> = rt::Global::new(Ptr::null());

impl GlobalGCInfoTable {
    /// Sets up the table with the provided `page_allocator`. Will use an internal
    /// allocator in case no PageAllocator is provided. May be called multiple
    /// times with the same `page_allocator` argument.
    pub unsafe fn initialize(page_allocator: Ptr<PageAllocator>) {
        if INITIALIZE_TABLE_GUARD.begin() {
            INITIALIZE_TABLE.p().construct(page_allocator, get_global_oom_handler());
            INITIALIZE_TABLE_GUARD.end();
        }
        if (*GLOBAL_TABLE.p()).is_null() {
            *GLOBAL_TABLE.p().m() = INITIALIZE_TABLE.p().get();
        } else {
            check_eq!(
                page_allocator,
                (*GLOBAL_TABLE.p()).allocator(),
                c"&page_allocator == &global_table_->allocator()"
            );
        }
    }
}

pub static INITIALIZE_TABLE: rt::Global<LeakyObjectGCInfoTable> = rt::Global::zeroed();

pub static INITIALIZE_TABLE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl GCInfoTable {
    /// Refer through GlobalGCInfoTable for retrieving the global table outside
    /// of testing code.
    pub unsafe fn construct(&self, page_allocator: Ptr<PageAllocator>, oom_handler: Ptr<FatalOutOfMemoryHandler>) {
        self.m().page_allocator = page_allocator;
        self.m().oom_handler = oom_handler;
        self.m().table = Ptr::new(((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_pages)(
            self.page_allocator.raw(),
            ptr::null_mut(),
            self.max_table_size(),
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(self.page_allocator.raw()),
            PageAllocatorPermission::NoAccess as u32,
        ) as *mut GCInfo);
        self.m().read_only_table_end = self.table.cast();
        self.m().current_index = Self::MIN_INDEX;
        self.m().limit = 0;
        self.table_mutex.construct();
        if self.table.is_null() {
            self.oom_handler.call(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Oilpan: GCInfoTable initial reservation.".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_334_VALUE_2.p() }),
            );
        }
        self.resize();
    }

    pub unsafe fn destroy(&self) {
        ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).release_pages)(
            self.page_allocator.raw(),
            self.table.raw() as *mut rt::c_void,
            self.max_table_size(),
            0,
        );
        self.table_mutex.destroy();
    }

    pub unsafe fn max_table_size(&self) -> usize {
        round_up_usize(
            Self::MAX_INDEX as usize * ENTRY_SIZE,
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(self.page_allocator.raw())
                as isize,
        )
    }

    pub unsafe fn initial_table_limit(&self) -> u16 {
        // Different OSes have different page sizes, so we have to choose the minimum
        // of memory wanted and OS page size.
        let memory_wanted = Self::INITIAL_WANTED_LIMIT as usize * ENTRY_SIZE;
        let initial_limit = round_up_usize(
            memory_wanted,
            ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(self.page_allocator.raw())
                as isize,
        ) / ENTRY_SIZE;
        let _cmp = u16::MAX as usize > initial_limit;
        rt::check!(_cmp, v8_fatal, c"std::numeric_limits<GCInfoIndex>::max() > initial_limit");
        (Self::MAX_INDEX as usize).min(initial_limit) as u16
    }

    pub unsafe fn resize(&self) {
        let new_limit = if self.limit != 0 { 2 * self.limit as i32 } else { self.initial_table_limit() as i32 } as u16;
        check_gt!(new_limit, self.limit, c"new_limit > limit_");
        let old_committed_size = self.limit as usize * ENTRY_SIZE;
        let new_committed_size = new_limit as usize * ENTRY_SIZE;
        check_2!(self.table, c"table_");
        check_eq!(
            0,
            rt::rem(
                new_committed_size,
                ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(
                    self.page_allocator.raw()
                )
            ),
            c"0u == new_committed_size % page_allocator_.AllocatePageSize()"
        );
        check_ge!(self.max_table_size(), new_committed_size, c"MaxTableSize() >= new_committed_size");
        // Recommit new area as read/write.
        let current_table_end = self.table.cast::<u8>().add(old_committed_size);
        let table_size_delta = new_committed_size.wrapping_sub(old_committed_size);
        if !((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
            self.page_allocator.raw(),
            current_table_end.raw() as *mut rt::c_void,
            table_size_delta,
            PageAllocatorPermission::ReadWrite as u32,
        ) {
            self.oom_handler.call(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Oilpan: GCInfoTable resize.".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_644_VALUE_2.p() }),
            );
        }
        // Recommit old area as read-only.
        if self.read_only_table_end != current_table_end {
            let read_only_delta = rt::ptr_diff(current_table_end, self.read_only_table_end) as usize;
            check!(
                ((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).set_permissions)(
                    self.page_allocator.raw(),
                    self.read_only_table_end.raw() as *mut rt::c_void,
                    read_only_delta,
                    PageAllocatorPermission::Read as u32
                ),
                c"page_allocator_.SetPermissions(read_only_table_end_, read_only_delta, PageAllocator::kRead)"
            );
            self.m().read_only_table_end = self.read_only_table_end.add(read_only_delta);
        }
        // Check that newly-committed memory is zero-initialized.
        self.check_memory_is_zeroed(current_table_end.cast(), table_size_delta / size_of::<usize>());
        self.m().limit = new_limit;
    }

    pub unsafe fn check_memory_is_zeroed(&self, base: Ptr<usize>, len: usize) {}

    pub unsafe fn register_new_gc_info(
        &self,
        registered_index: Ptr<atomic<u16, __atomic_base<u16>>>,
        info: Ptr<GCInfo>,
    ) -> u16 {
        // Ensuring a new index involves current index adjustment as well as
        // potentially resizing the table. For simplicity we use a lock.
        let _guard = rt::scoped(MutexGuard::new(self.table_mutex.p()));
        // Check the registered index again after taking the lock as some other
        // thread may have registered the info at the same time.
        let index = registered_index.load(MEMORY_ORDER_RELAXED);
        if index != 0 {
            return index;
        }
        if self.current_index == self.limit {
            self.resize();
        }
        let new_index = self.current_index;
        self.m().current_index = new_index.wrapping_add(1);
        let _cmp = new_index < Self::MAX_INDEX;
        rt::check!(_cmp, v8_fatal, c"new_index < GCInfoTable::kMaxIndex");
        *self.table.offset(new_index as isize).m() = *info;
        registered_index.store(new_index, MEMORY_ORDER_RELEASE);
        new_index
    }
}
