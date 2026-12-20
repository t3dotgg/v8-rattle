// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/gc-info-table.cc, src/heap/cppgc-internal/gc-info-table.h
// What libv8.so has in another form than src/heap/cppgc_internal/gc_info_table.rs, or alone.

use super::*;
use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::{PageAllocatorPermission, PageAllocatorVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::memory::allocator;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_805_VALUE_2, SOURCE_LOCATION_IMPL_832_VALUE_2, source_location};
use crate::lib::string::string;
use crate::src::base::lazy_instance::{ConstructWithPlatformAllocator, LeakyObject};
use crate::src::base::logging::{check, check_2, check_ge_2, v8_fatal};
use crate::src::base::macros::round_up_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::base::logging::{
    cmp_eq_impl_u32, cmp_eq_impl_void_2, cmp_gt_impl_u16_u16, cmp_gt_impl_u16_usize, cmp_lt_impl_u16,
};
use crate::src::heap::cppgc_internal::platform::{FatalOutOfMemoryHandler, get_global_oom_handler};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTable {
    pub page_allocator: *mut PageAllocator,
    pub oom_handler: *mut FatalOutOfMemoryHandler,
    /// Holds the per-class GCInfo descriptors; each HeapObjectHeader keeps an
    /// index into this table.
    pub table: *mut GCInfo,
    pub read_only_table_end: *mut u8,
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
    pub unsafe fn gc_info_from_index(this: *const Self, index: u16) -> *const GCInfo {
        (*this).table.offset(index as isize)
    }

    #[inline]
    pub unsafe fn number_of_gc_infos(this: *const Self) -> u16 { (*this).current_index }

    #[inline]
    pub unsafe fn limit_for_testing(this: *const Self) -> u16 { (*this).limit }

    #[inline]
    pub unsafe fn table_slot_for_testing(this: *mut Self, index: u16) -> *mut GCInfo {
        (*this).table.offset(index as isize)
    }

    #[inline]
    pub unsafe fn allocator(this: *const Self) -> *mut PageAllocator { (*this).page_allocator }
}

impl GlobalGCInfoTable {
    /// Accessors for the singleton table.
    #[inline]
    pub unsafe fn get_mutable() -> *mut GCInfoTable { *GLOBAL_TABLE.p() }

    #[inline]
    pub unsafe fn get() -> *const GCInfoTable { *GLOBAL_TABLE.p() }

    #[inline]
    pub unsafe fn gc_info_from_index(index: u16) -> *const GCInfo {
        GCInfoTable::gc_info_from_index(Self::get(), index)
    }
}

/// GCInfoTable::table, the table which holds GCInfos, is maintained as a
/// contiguous array reserved upfront. Subparts of the array are (re-)committed
/// as read/write or read-only in OS pages, whose size is a power of 2. To avoid
/// having GCInfos that cross the boundaries between these subparts we force the
/// size of GCInfo to be a power of 2 as well.
pub const ENTRY_SIZE: usize = size_of::<GCInfo>();

const _: () =
    assert!(ENTRY_SIZE > 0 && (ENTRY_SIZE & (ENTRY_SIZE - 1)) == 0, "GCInfoTable entries size must be power of two");

pub static GLOBAL_TABLE: rt::Global<*mut GCInfoTable> = rt::Global::new(std::ptr::null_mut::<GCInfoTable>());

impl GlobalGCInfoTable {
    /// Sets up the table with the provided `page_allocator`. Will use an internal
    /// allocator in case no PageAllocator is provided. May be called multiple
    /// times with the same `page_allocator` argument.
    pub unsafe fn initialize(page_allocator: *mut PageAllocator) {
        if INITIALIZE_TABLE_GUARD.begin() {
            LeakyObject::<GCInfoTable>::construct_page_allocator::<*mut FatalOutOfMemoryHandler>(
                INITIALIZE_TABLE.p(),
                page_allocator,
                get_global_oom_handler(),
            );
            INITIALIZE_TABLE_GUARD.end();
        }
        if (*GLOBAL_TABLE.p()).is_null() {
            *GLOBAL_TABLE.p() = LeakyObject::<GCInfoTable>::get(INITIALIZE_TABLE.p());
        } else {
            let _cmp = cmp_eq_impl_void_2::<PageAllocator>(page_allocator, GCInfoTable::allocator(*GLOBAL_TABLE.p()));
            rt::check!(_cmp, v8_fatal, c"&page_allocator == &global_table_->allocator()");
        }
    }
}

pub static INITIALIZE_TABLE: rt::Global<LeakyObject<GCInfoTable>> = rt::Global::zeroed();

pub static INITIALIZE_TABLE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl GCInfoTable {
    /// Refer through GlobalGCInfoTable for retrieving the global table outside
    /// of testing code.
    pub unsafe fn construct(
        this: *mut Self,
        page_allocator: *mut PageAllocator,
        oom_handler: *mut FatalOutOfMemoryHandler,
    ) {
        (*this).page_allocator = page_allocator;
        (*this).oom_handler = oom_handler;
        (*this).table = ((**((*this).page_allocator as *const *const PageAllocatorVtable)).allocate_pages)(
            (*this).page_allocator,
            std::ptr::null_mut::<rt::c_void>(),
            Self::max_table_size(this),
            ((**((*this).page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(
                (*this).page_allocator,
            ),
            PageAllocatorPermission::NoAccess as u32,
        ) as *mut GCInfo;
        (*this).read_only_table_end = (*this).table as *mut u8;
        (*this).current_index = Self::MIN_INDEX;
        (*this).limit = 0;
        Mutex::construct(&raw mut (*this).table_mutex);
        if (*this).table.is_null() {
            FatalOutOfMemoryHandler::call(
                (*this).oom_handler,
                &rt::scoped(string::with_s(
                    c"Oilpan: GCInfoTable initial reservation.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_805_VALUE_2.p() }),
            );
        }
        Self::resize(this);
    }
}

rt::forward!(GCInfoTable as ConstructWithPlatformAllocator<*mut FatalOutOfMemoryHandler>: construct(this: *mut Self, page_allocator: *mut PageAllocator, oom_handler: *mut FatalOutOfMemoryHandler) = Self::construct);

impl GCInfoTable {
    pub unsafe fn destroy(this: *mut Self) {
        ((**((*this).page_allocator as *const *const PageAllocatorVtable)).release_pages)(
            (*this).page_allocator,
            (*this).table as *mut rt::c_void,
            Self::max_table_size(this),
            0,
        );
        Mutex::destroy(&raw mut (*this).table_mutex);
    }
}

rt::forward!(GCInfoTable as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl GCInfoTable {
    pub unsafe fn max_table_size(this: *const Self) -> usize {
        round_up_usize(
            Self::MAX_INDEX as usize * ENTRY_SIZE,
            ((**((*this).page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(
                (*this).page_allocator,
            ) as isize,
        )
    }

    pub unsafe fn initial_table_limit(this: *const Self) -> u16 {
        // Different OSes have different page sizes, so we have to choose the minimum
        // of memory wanted and OS page size.
        let memory_wanted = Self::INITIAL_WANTED_LIMIT as usize * ENTRY_SIZE;
        let initial_limit = round_up_usize(
            memory_wanted,
            ((**((*this).page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(
                (*this).page_allocator,
            ) as isize,
        ) / ENTRY_SIZE;
        let _cmp = cmp_gt_impl_u16_usize(u16::MAX, initial_limit);
        rt::check!(_cmp, v8_fatal, c"std::numeric_limits<GCInfoIndex>::max() > initial_limit");
        (Self::MAX_INDEX as usize).min(initial_limit) as u16
    }

    pub unsafe fn resize(this: *mut Self) {
        let new_limit =
            if (*this).limit != 0 { 2 * (*this).limit as i32 } else { Self::initial_table_limit(this) as i32 } as u16;
        let _cmp = cmp_gt_impl_u16_u16(new_limit, (*this).limit);
        rt::check!(_cmp, v8_fatal, c"new_limit > limit_");
        let old_committed_size = (*this).limit as usize * ENTRY_SIZE;
        let new_committed_size = new_limit as usize * ENTRY_SIZE;
        check_2!((*this).table, c"table_");
        let _cmp = cmp_eq_impl_u32(
            0,
            rt::rem(
                new_committed_size,
                ((**((*this).page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(
                    (*this).page_allocator,
                ),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"0u == new_committed_size % page_allocator_.AllocatePageSize()");
        check_ge_2!(Self::max_table_size(this), new_committed_size, c"MaxTableSize() >= new_committed_size");
        // Recommit new area as read/write.
        let current_table_end = ((*this).table as *mut u8).add(old_committed_size);
        let table_size_delta = new_committed_size.wrapping_sub(old_committed_size);
        if !((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_permissions)(
            (*this).page_allocator,
            current_table_end as *mut rt::c_void,
            table_size_delta,
            PageAllocatorPermission::ReadWrite as u32,
        ) {
            FatalOutOfMemoryHandler::call(
                (*this).oom_handler,
                &rt::scoped(string::with_s(c"Oilpan: GCInfoTable resize.".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_832_VALUE_2.p() }),
            );
        }
        // Recommit old area as read-only.
        if (*this).read_only_table_end != current_table_end {
            let read_only_delta = rt::ptr_diff(current_table_end, (*this).read_only_table_end) as usize;
            check!(
                ((**((*this).page_allocator as *const *const PageAllocatorVtable)).set_permissions)(
                    (*this).page_allocator,
                    (*this).read_only_table_end as *mut rt::c_void,
                    read_only_delta,
                    PageAllocatorPermission::Read as u32
                ),
                c"page_allocator_.SetPermissions(read_only_table_end_, read_only_delta, PageAllocator::kRead)"
            );
            (*this).read_only_table_end = (*this).read_only_table_end.add(read_only_delta);
        }
        // Check that newly-committed memory is zero-initialized.
        Self::check_memory_is_zeroed(this, current_table_end as *mut usize, table_size_delta / size_of::<usize>());
        (*this).limit = new_limit;
    }

    pub unsafe fn check_memory_is_zeroed(this: *mut Self, base: *mut usize, len: usize) {}

    pub unsafe fn register_new_gc_info(
        this: *mut Self,
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
        info: *const GCInfo,
    ) -> u16 {
        // Ensuring a new index involves current index adjustment as well as
        // potentially resizing the table. For simplicity we use a lock.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).table_mutex));
        // Check the registered index again after taking the lock as some other
        // thread may have registered the info at the same time.
        let index = __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::load(
            &raw const (*registered_index).base.base,
            MEMORY_ORDER_RELAXED,
        );
        if index != 0 {
            return index;
        }
        if (*this).current_index == (*this).limit {
            Self::resize(this);
        }
        let new_index = (*this).current_index;
        (*this).current_index = new_index.wrapping_add(1);
        let _cmp = cmp_lt_impl_u16(new_index, Self::MAX_INDEX);
        rt::check!(_cmp, v8_fatal, c"new_index < GCInfoTable::kMaxIndex");
        *(*this).table.offset(new_index as isize) = *info;
        __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::store(
            &raw mut (*registered_index).base.base,
            new_index,
            MEMORY_ORDER_RELEASE,
        );
        new_index
    }
}
