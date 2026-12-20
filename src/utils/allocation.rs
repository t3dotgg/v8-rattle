// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/allocation.cc, src/utils/allocation.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_maybe::{Dtor, New};
use crate::include::v8_platform::{
    PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission, VirtualAddressSpace,
};
use crate::lib::memory::{OperatorDelete_2, default_delete, unique_ptr};
use crate::src::base::{page_allocator, virtual_address_space};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{BoundedPageAllocator, PageFreeingMode, PageInitializationMode};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, check_eq_3, cmp_ne_impl_usize, v8_fatal};
use crate::src::base::macros::{aligned_address, is_aligned, round_down_usize, round_up_usize};
use crate::src::base::platform::memory;
use crate::src::base::platform::memory::{AllocationResult, aligned_alloc, free, malloc};
use crate::src::codegen::machine_type::MachineType;
use crate::src::copies::base::platform::memory::allocate_at_least;
use crate::src::copies::lib::memory::make_unique_bounded_page_allocator;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::memory_pool::{Ctor, MemoryPool};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::utils::memcopy::mem_copy;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Platform;

// This file defines memory allocation functions. If a first attempt at an
// allocation fails, these functions call back into the embedder, then attempt
// the allocation a second time. The embedder callback must not reenter V8.

/// Superclass for classes managed with new & delete.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Malloced {
    pub _empty: u8,
}

pub unsafe fn new_array<T: Copy>(size: usize) -> *mut T {
    let mut result = rt::operator_new_array_nothrow(rt::array_size::<T>(size, 0)) as *mut T;
    if result.is_null() {
        on_critical_memory_pressure();
        result = rt::operator_new_array_nothrow(rt::array_size::<T>(size, 0)) as *mut T;
        if result.is_null() {
            V8::fatal_process_out_of_memory(ptr::null_mut(), c"NewArray".as_ptr(), NO_OOM_DETAILS.p());
        }
    }
    result
}

pub unsafe fn new_array_machine_type(size: usize) -> *mut MachineType {
    let p = rt::operator_new_array_nothrow(rt::array_size::<MachineType>(size, 0)) as *mut MachineType;
    if !p.is_null() {
        rt::construct_array(p, size, |e_2| *e_2 = MachineType::new());
    }
    let mut result = p;
    if result.is_null() {
        on_critical_memory_pressure();
        let p_2 = rt::operator_new_array_nothrow(rt::array_size::<MachineType>(size, 0)) as *mut MachineType;
        if !p_2.is_null() {
            rt::construct_array(p_2, size, |e_4| *e_4 = MachineType::new());
        }
        result = p_2;
        if result.is_null() {
            V8::fatal_process_out_of_memory(ptr::null_mut(), c"NewArray".as_ptr(), NO_OOM_DETAILS.p());
        }
    }
    result
}

pub unsafe fn new_array_with_default_val(size: usize, default_val: MachineType) -> *mut MachineType {
    let result = new_array::<u8>(size_of::<MachineType>().wrapping_mul(size)) as *mut MachineType;
    for i in 0..size {
        *result.add(i) = default_val;
    }
    result
}

pub unsafe fn delete_array<T: Copy>(array: *mut T) {
    if !array.is_null() {
        rt::operator_delete_array(array as *mut rt::c_void);
    }
}

pub unsafe fn delete_array_const<T: Copy>(array: *const T) {
    if !(array as *mut T).is_null() {
        rt::operator_delete_array(array as *mut rt::c_void);
    }
}

/// Allocation policy for allocating in the C free store using malloc
/// and free. Used as the default policy for lists.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeStoreAllocationPolicy {
    pub _empty: u8,
}

impl FreeStoreAllocationPolicy {
    #[inline(always)]
    pub unsafe fn allocate_array(this: *mut Self, length: usize) -> *mut usize {
        Malloced::operator_new(length.wrapping_mul(size_of::<usize>())) as *mut usize
    }

    #[inline(always)]
    pub unsafe fn delete_array(this: *mut Self, p: *mut usize, length: usize) {
        Malloced::operator_delete(p as *mut rt::c_void);
    }
}

/// Returns the appropriate page allocator to use for ArrayBuffer backing
/// stores. If the sandbox is enabled, these must be allocated inside the
/// sandbox and so this will be the SandboxPageAllocator. Otherwise it will be
/// the PlatformPageAllocator.
#[inline]
pub unsafe fn get_array_buffer_page_allocator() -> *mut PageAllocator { get_sandbox_page_allocator() }

#[inline]
pub unsafe fn set_permissions(
    page_allocator: *mut PageAllocator,
    address: usize,
    size: usize,
    access: PageAllocatorPermission,
) -> bool {
    set_permissions_void(page_allocator, address as *mut rt::c_void, size, access)
}

/// Defines whether the address space reservation is going to be used for
/// allocating executable pages.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JitPermission {
    NoJit,
    MapAsJittable,
}

/// Represents and controls an area of reserved memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemory {
    /// Page allocator that controls the virtual memory.
    pub page_allocator: *mut PageAllocator,
    pub region: AddressRegion,
}

impl VirtualMemory {
    /// Construct a virtual memory by assigning it some already mapped address
    /// and size.
    #[inline]
    // DCHECK_NOT_NULL(page_allocator);
    // DCHECK(is_aligned(address, page_allocator->allocate_page_size()));
    // DCHECK(is_aligned(size, page_allocator->commit_page_size()));
    pub unsafe fn new(page_allocator: *mut PageAllocator, address: usize, size: usize) -> Self {
        Self { page_allocator, region: AddressRegion::with_address(address, size) }
    }

    /// Move constructor.
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).page_allocator = ptr::null_mut();
        (*this).region = AddressRegion::new();
        Self::assign_move(this, other);
    }

    /// Move assignment operator.
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        rt::dcheck!(!Self::is_reserved(this));
        (*this).page_allocator = (*other).page_allocator;
        (*this).region = (*other).region;
        Self::reset(other);
        this
    }

    /// Returns whether the memory has been reserved.
    #[inline]
    pub unsafe fn is_reserved(this: *const Self) -> bool { (*this).region.begin() != NULL_ADDRESS }

    #[inline]
    pub unsafe fn region(this: *const Self) -> *const AddressRegion { &raw const (*this).region }

    /// Returns the start address of the reserved memory.
    /// If the memory was reserved with an alignment, this address is not
    /// necessarily aligned. The user might need to round it up to a multiple of
    /// the alignment to get the start of the aligned block.
    #[inline]
    // DCHECK(is_reserved());
    pub unsafe fn address(this: *const Self) -> usize { (*this).region.begin() }

    #[inline]
    // DCHECK(is_reserved());
    pub unsafe fn end(this: *const Self) -> usize { (*this).region.end() }

    /// Returns the size of the reserved memory. The returned value is only
    /// meaningful when is_reserved() returns true.
    /// If the memory was reserved with an alignment, this size may be larger
    /// than the requested size.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).region.size() }

    #[inline]
    pub unsafe fn in_vm(this: *const Self, address: usize, size: usize) -> bool {
        (*this).region.contains_with_size(address, size)
    }
}

impl rt::Destroy for VirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut VirtualMemory) { VirtualMemory::destroy(this) }
}

rt::forward!(VirtualMemory as Ctor<*mut VirtualMemory, 0, (), (), (), (), (), (), (), (), (), ()>: ctor(this: *mut Self, other: *mut Self) = Self::construct_move);

/// Represents a VirtualMemory reservation along with a BoundedPageAllocator that
/// can be used to allocate within the reservation.
///
/// Virtual memory cages are used for the pointer compression cage, the code
/// ranges (on platforms that require code ranges), and trusted ranges (when the
/// sandbox is enabled). They are configurable via ReservationParams.
///
/// +-----------+------------ ~~~ --+- ~~~ -+
/// |    ...    |   ...             |  ...  |
/// +-----------+------------ ~~~ --+- ~~~ -+
/// ^           ^
/// cage base   allocatable base
///
///             <------------------->
///               allocatable size
/// <------------------------------->
///              cage size
/// <--------------------------------------->
///            reservation size
///
/// - The reservation is made using ReservationParams::page_allocator.
/// - cage base is the start of the virtual memory reservation and the base
///   address of the cage.
/// - allocatable base is the cage base rounded up to the nearest
///   ReservationParams::page_size, and is the start of the allocatable area for
///   the BoundedPageAllocator.
/// - cage size is the size of the area from cage base to the end of the
///   allocatable area.
///
/// - The reservation size is configured by ReservationParams::reservation_size
///   but it might be actually bigger if we end up over-reserving the virtual
///   address space.
///
/// Additionally,
/// - The alignment of the cage base is configured by
///   ReservationParams::base_alignment.
/// - The page size of the BoundedPageAllocator is configured by
///   ReservationParams::page_size.
/// - A hint for the value of start can be passed by
///   ReservationParams::requested_start_hint and it must be aligned to
///   ReservationParams::base_alignment.
///
/// The configuration is subject to the following alignment requirements.
/// Below, allocate_page_size is short for
/// ReservationParams::page_allocator->allocate_page_size().
///
/// - The reservation size must be AllocatePageSize-aligned.
/// - If the base alignment is not ANY_BASE_ALIGNMENT then the base alignment
///   must be AllocatePageSize-aligned.
/// - The base alignment may be ANY_BASE_ALIGNMENT to denote any alignment is
///   acceptable. In this case the base bias size does not need to be aligned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemoryCage {
    pub vptr: *const rt::Table,
    pub base: usize,
    pub size: usize,
    pub page_allocator: unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>>,
    pub reservation: VirtualMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReservationParams {
    /// The allocator to use to reserve the virtual memory.
    pub page_allocator: *mut PageAllocator,
    /// See diagram above.
    pub reservation_size: usize,
    pub base_alignment: usize,
    pub page_size: usize,
    pub requested_start_hint: usize,
    pub permissions: PageAllocatorPermission,
    pub page_initialization_mode: PageInitializationMode,
    pub page_freeing_mode: PageFreeingMode,
}

impl ReservationParams {
    pub const ANY_BASE_ALIGNMENT: usize = 1;
}

impl VirtualMemoryCage {
    #[inline]
    pub unsafe fn base(this: *const Self) -> usize { (*this).base }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn region(this: *const Self) -> AddressRegion { AddressRegion::with_address((*this).base, (*this).size) }

    #[inline]
    pub unsafe fn page_allocator(this: *const Self) -> *mut BoundedPageAllocator { (*this).page_allocator.get() }

    #[inline]
    pub unsafe fn reservation(this: *mut Self) -> *mut VirtualMemory { &raw mut (*this).reservation }

    #[inline]
    // DCHECK_EQ(base != NULL_ADDRESS, reservation.is_reserved());
    // DCHECK_EQ(base != NULL_ADDRESS, size != 0);
    pub unsafe fn is_reserved(this: *const Self) -> bool { VirtualMemory::is_reserved(&raw const (*this).reservation) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualMemoryCageVtable {
    pub destroy: unsafe fn(*mut VirtualMemoryCage),
    pub delete: unsafe fn(*mut VirtualMemoryCage),
}

impl rt::Destroy for VirtualMemoryCage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VirtualMemoryCage) { VirtualMemoryCage::destroy(this) }
}

pub static VIRTUAL_MEMORY_CAGE_VTABLE: rt::Const<(rt::VTable<VirtualMemoryCageVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VirtualMemoryCageVtable {
            destroy: VirtualMemoryCage::destroy,
            delete: |p0| unsafe {
                VirtualMemoryCage::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageAllocatorInitializer {
    pub page_allocator: *mut PageAllocator,
}

#[cfg(not(feature = "libv8.so"))]
impl PageAllocatorInitializer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { page_allocator: Platform::dyn_get_page_allocator(V8::get_current_platform()) };
        if this.page_allocator.is_null() {
            if DEFAULT_PAGE_ALLOCATOR_GUARD.begin() {
                LeakyObject::<page_allocator::PageAllocator>::construct_2(DEFAULT_PAGE_ALLOCATOR.p());
                DEFAULT_PAGE_ALLOCATOR_GUARD.end();
            }
            this.page_allocator =
                LeakyObject::<page_allocator::PageAllocator>::get(DEFAULT_PAGE_ALLOCATOR.p()) as *mut PageAllocator;
        }
        this
    }
}

pub static DEFAULT_PAGE_ALLOCATOR: rt::Global<LeakyObject<page_allocator::PageAllocator>> = rt::Global::zeroed();

pub static DEFAULT_PAGE_ALLOCATOR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl PageAllocatorInitializer {
    #[inline]
    pub unsafe fn page_allocator(self) -> *mut PageAllocator { self.page_allocator }

    #[inline]
    pub unsafe fn set_page_allocator_for_testing(this: *mut Self, allocator: *mut PageAllocator) {
        (*this).page_allocator = allocator;
    }
}

rt::forward!(PageAllocatorInitializer as New: new() -> Self = Self::new);

pub unsafe fn get_page_allocator_initializer() -> *mut PageAllocatorInitializer {
    if GET_PAGE_ALLOCATOR_INITIALIZER_OBJECT_GUARD.begin() {
        LeakyObject::<PageAllocatorInitializer>::construct_3(GET_PAGE_ALLOCATOR_INITIALIZER_OBJECT.p());
        GET_PAGE_ALLOCATOR_INITIALIZER_OBJECT_GUARD.end();
    }
    LeakyObject::<PageAllocatorInitializer>::get(GET_PAGE_ALLOCATOR_INITIALIZER_OBJECT.p())
}

pub static GET_PAGE_ALLOCATOR_INITIALIZER_OBJECT: rt::Global<LeakyObject<PageAllocatorInitializer>> =
    rt::Global::zeroed();

pub static GET_PAGE_ALLOCATOR_INITIALIZER_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// We will attempt allocation this many times. After each failure, we call
/// on_critical_memory_pressure to try to free some memory.
pub const ALLOCATION_TRIES: i32 = 2;

// DCHECK_NOT_NULL(get_page_allocator_initializer()->page_allocator());
pub unsafe fn get_platform_page_allocator() -> *mut PageAllocator {
    (*get_page_allocator_initializer()).page_allocator()
}

pub unsafe fn get_platform_virtual_address_space() -> *mut VirtualAddressSpace {
    if GET_PLATFORM_VIRTUAL_ADDRESS_SPACE_VAS_GUARD.begin() {
        LeakyObject::<virtual_address_space::VirtualAddressSpace>::construct_2(
            GET_PLATFORM_VIRTUAL_ADDRESS_SPACE_VAS.p(),
        );
        GET_PLATFORM_VIRTUAL_ADDRESS_SPACE_VAS_GUARD.end();
    }
    LeakyObject::<virtual_address_space::VirtualAddressSpace>::get(GET_PLATFORM_VIRTUAL_ADDRESS_SPACE_VAS.p())
        as *mut VirtualAddressSpace
}

pub static GET_PLATFORM_VIRTUAL_ADDRESS_SPACE_VAS: rt::Global<LeakyObject<virtual_address_space::VirtualAddressSpace>> =
    rt::Global::zeroed();

pub static GET_PLATFORM_VIRTUAL_ADDRESS_SPACE_VAS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn get_sandbox_page_allocator() -> *mut PageAllocator {
    check!(Sandbox::is_initialized(Sandbox::current()), c"Sandbox::current()->is_initialized()");
    Sandbox::page_allocator(Sandbox::current())
}

pub unsafe fn set_platform_page_allocator_for_testing(new_page_allocator: *mut PageAllocator) -> *mut PageAllocator {
    let old_page_allocator = get_platform_page_allocator();
    PageAllocatorInitializer::set_page_allocator_for_testing(get_page_allocator_initializer(), new_page_allocator);
    old_page_allocator
}

impl Malloced {
    pub unsafe fn operator_new(size: usize) -> *mut rt::c_void {
        let result = alloc_with_retry(size, Some(malloc));
        if result.is_null() {
            V8::fatal_process_out_of_memory(ptr::null_mut(), c"Malloced operator new".as_ptr(), NO_OOM_DETAILS.p());
        }
        result
    }

    pub unsafe fn operator_delete(p: *mut rt::c_void) { free(p); }
}

rt::forward!(Malloced as OperatorDelete_2: operator_delete(p: *mut rt::c_void) = Self::operator_delete);

pub unsafe fn str_dup(str_: *const i8) -> *mut i8 {
    let length: usize = rt::strlen(str_);
    let result = new_array::<i8>(length.wrapping_add(1));
    mem_copy(result as *mut rt::c_void, str_ as *const rt::c_void, length);
    *result.add(length) = 0;
    result
}

pub unsafe fn str_n_dup(str_: *const i8, n: usize) -> *mut i8 {
    let mut length: usize = rt::strlen(str_);
    if n < length {
        length = n;
    }
    let result = new_array::<i8>(length.wrapping_add(1));
    mem_copy(result as *mut rt::c_void, str_ as *const rt::c_void, length);
    *result.add(length) = 0;
    result
}

/// Performs a malloc, with retry logic on failure. Returns nullptr on failure.
/// Call free to release memory allocated with this function.
pub unsafe fn alloc_with_retry(size: usize, malloc_fn: Option<unsafe fn(usize) -> *mut rt::c_void>) -> *mut rt::c_void {
    let mut result: *mut rt::c_void = ptr::null_mut();
    for _ in 0..ALLOCATION_TRIES {
        result = rt::known(malloc_fn)(size);
        if !result.is_null() {
            break;
        }
        on_critical_memory_pressure();
    }
    result
}

/// Performs a malloc, with retry logic on failure. Returns nullptr on failure.
/// Call free to release memory allocated with this function.
pub unsafe fn alloc_at_least_with_retry(size: usize) -> AllocationResult<*mut rt::c_void> {
    let mut result = AllocationResult::<*mut i8> { ptr: ptr::null_mut(), count: 0 };
    for _ in 0..ALLOCATION_TRIES {
        result = allocate_at_least(size);
        if !result.ptr.is_null() {
            break;
        }
        on_critical_memory_pressure();
    }
    AllocationResult::<*mut rt::c_void> { ptr: result.ptr as *mut rt::c_void, count: result.count }
}

pub unsafe fn aligned_alloc_with_retry(size: usize, alignment: usize) -> *mut rt::c_void {
    let mut result: *mut rt::c_void = ptr::null_mut();
    for _ in 0..ALLOCATION_TRIES {
        result = aligned_alloc(size, alignment);
        if !result.is_null() {
            return result;
        }
        on_critical_memory_pressure();
    }
    V8::fatal_process_out_of_memory(ptr::null_mut(), c"AlignedAlloc".as_ptr(), NO_OOM_DETAILS.p())
}

pub unsafe fn aligned_free(ptr: *mut rt::c_void) { memory::aligned_free(ptr); }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn allocate_page_size() -> usize { PageAllocator::allocate_page_size(get_platform_page_allocator()) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn commit_page_size() -> usize { PageAllocator::commit_page_size(get_platform_page_allocator()) }

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn get_random_mmap_addr() -> *mut rt::c_void {
    PageAllocator::get_random_mmap_addr(get_platform_page_allocator())
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn allocate_pages(
    page_allocator: *mut PageAllocator,
    size: usize,
    alignment: usize,
    access: PageAllocatorPermission,
    mut hint: PageAllocatorAllocationHint,
) -> *mut rt::c_void {
    rt::dcheck!(!page_allocator.is_null());
    rt::dcheck!(is_aligned(hint.address() as usize, alignment));
    rt::dcheck!(is_aligned(size, PageAllocator::allocate_page_size(page_allocator)));
    if hint.address().is_null() && V8_FLAGS.randomize_all_allocations.to_value() {
        hint = hint.with_address(aligned_address(PageAllocator::get_random_mmap_addr(page_allocator), alignment));
    }
    let mut result: *mut rt::c_void = ptr::null_mut();
    for _ in 0..ALLOCATION_TRIES {
        result = PageAllocator::dyn_allocate_pages(page_allocator, size, alignment, access, hint);
        if !result.is_null() {
            break;
        }
        on_critical_memory_pressure();
    }
    result
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn free_pages(page_allocator: *mut PageAllocator, address: *mut rt::c_void, size: usize) {
    rt::dcheck!(!page_allocator.is_null());
    rt::dcheck!(is_aligned(size, PageAllocator::allocate_page_size(page_allocator)));
    if !PageAllocator::free_pages(page_allocator, address, size) {
        V8::fatal_process_out_of_memory(ptr::null_mut(), c"FreePages".as_ptr(), NO_OOM_DETAILS.p());
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn release_pages(
    page_allocator: *mut PageAllocator,
    address: *mut rt::c_void,
    size: usize,
    new_size: usize,
) {
    rt::dcheck!(!page_allocator.is_null());
    rt::dcheck!(new_size < size);
    rt::dcheck!(is_aligned(new_size, PageAllocator::commit_page_size(page_allocator)));
    check!(
        PageAllocator::release_pages(page_allocator, address, size, new_size),
        c"page_allocator->ReleasePages(address, size, new_size)"
    );
}

// DCHECK_NOT_NULL(page_allocator);
#[cfg(not(feature = "libv8.so"))]
pub unsafe fn set_permissions_void(
    page_allocator: *mut PageAllocator,
    address: *mut rt::c_void,
    size: usize,
    access: PageAllocatorPermission,
) -> bool {
    PageAllocator::set_permissions(page_allocator, address, size, access)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn on_critical_memory_pressure() {
    if V8_FLAGS.memory_pool_release_on_malloc_failures.to_value() {
        MemoryPool::release_all_immediately(IsolateGroup::memory_pool(IsolateGroup::current()));
    }
    Platform::dyn_on_critical_memory_pressure(V8::get_current_platform());
}

impl VirtualMemory {
    pub unsafe fn construct(this: *mut Self) {
        (*this).page_allocator = ptr::null_mut();
        (*this).region = AddressRegion::new();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct_with_page_allocator(
        this: *mut Self,
        page_allocator: *mut PageAllocator,
        size: usize,
        hint: PageAllocatorAllocationHint,
        mut alignment: usize,
        permissions: PageAllocatorPermission,
    ) {
        (*this).page_allocator = page_allocator;
        (*this).region = AddressRegion::new();
        rt::dcheck!(!page_allocator.is_null());
        rt::dcheck!(is_aligned(size, PageAllocator::commit_page_size((*this).page_allocator)));
        let page_size = PageAllocator::allocate_page_size((*this).page_allocator);
        alignment = round_up_usize(alignment, page_size as isize);
        let address = allocate_pages(
            (*this).page_allocator,
            round_up_usize(size, page_size as isize),
            alignment,
            permissions,
            hint,
        ) as usize;
        if address != NULL_ADDRESS {
            rt::dcheck!(is_aligned(address, alignment));
            (*this).region = AddressRegion::with_address(address, size);
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        if Self::is_reserved(this) {
            Self::free(this);
        }
    }
}

rt::forward!(VirtualMemory as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl VirtualMemory {
    pub unsafe fn reset(this: *mut Self) {
        (*this).page_allocator = ptr::null_mut();
        (*this).region = AddressRegion::new();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_permissions(
        this: *mut Self,
        address: usize,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        check!(Self::in_vm(this, address, size), c"InVM(address, size)");
        let result = PageAllocator::set_permissions((*this).page_allocator, address as *mut rt::c_void, size, access);
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn recommit_pages(
        this: *mut Self,
        address: usize,
        size: usize,
        access: PageAllocatorPermission,
    ) -> bool {
        check!(Self::in_vm(this, address, size), c"InVM(address, size)");
        let result =
            PageAllocator::dyn_recommit_pages((*this).page_allocator, address as *mut rt::c_void, size, access);
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn resize(this: *mut Self, address: usize, new_size: usize, access: PageAllocatorPermission) -> bool {
        rt::dcheck!(is_aligned(new_size, PageAllocator::commit_page_size((*this).page_allocator)));
        rt::dcheck!((*this).region.size() <= new_size);
        if !PageAllocator::dyn_resize_allocation_at(
            (*this).page_allocator,
            address as *mut rt::c_void,
            (*this).region.size(),
            new_size,
            access,
        ) {
            return false;
        }
        AddressRegion::set_size(&raw mut (*this).region, new_size);
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn discard_system_pages(this: *mut Self, address: usize, size: usize) -> bool {
        check!(Self::in_vm(this, address, size), c"InVM(address, size)");
        let result = PageAllocator::dyn_discard_system_pages((*this).page_allocator, address as *mut rt::c_void, size);
        rt::dcheck!(result);
        result
    }

    pub unsafe fn release(this: *mut Self, free_start: usize) -> usize {
        rt::dcheck!(Self::is_reserved(this));
        rt::dcheck!(is_aligned(free_start, PageAllocator::commit_page_size((*this).page_allocator)));
        // Notice: Order is important here. The VirtualMemory object might live
        // inside the allocated region.

        let old_size = (*this).region.size();
        let free_size = old_size.wrapping_sub(free_start.wrapping_sub((*this).region.begin()));
        check!(Self::in_vm(this, free_start, free_size), c"InVM(free_start, free_size)");
        AddressRegion::set_size(&raw mut (*this).region, old_size.wrapping_sub(free_size));
        release_pages(
            (*this).page_allocator,
            (*this).region.begin() as *mut rt::c_void,
            old_size,
            (*this).region.size(),
        );
        free_size
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free(this: *mut Self) {
        rt::dcheck!(Self::is_reserved(this));
        // Notice: Order is important here. The VirtualMemory object might live
        // inside the allocated region.
        let page_allocator = (*this).page_allocator;
        let region = (*this).region;
        Self::reset(this);
        // free_pages expects size to be aligned to allocation granularity however
        // release_pages may leave size at only commit granularity. Align it here.
        free_pages(
            page_allocator,
            region.begin() as *mut rt::c_void,
            round_up_usize(region.size(), PageAllocator::allocate_page_size(page_allocator) as isize),
        );
    }
}

impl VirtualMemoryCage {
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = rt::table!(VIRTUAL_MEMORY_CAGE_VTABLE);
        (*this).base = NULL_ADDRESS;
        (*this).size = 0;
        (*this).page_allocator = unique_ptr::new();
        VirtualMemory::construct(&raw mut (*this).reservation);
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(VIRTUAL_MEMORY_CAGE_VTABLE);
        Self::free(this);
        VirtualMemory::destroy(&raw mut (*this).reservation);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).page_allocator);
    }

    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).vptr = rt::table!(VIRTUAL_MEMORY_CAGE_VTABLE);
        (*this).base = NULL_ADDRESS;
        (*this).size = 0;
        (*this).page_allocator = unique_ptr::new();
        VirtualMemory::construct(&raw mut (*this).reservation);
        Self::assign_move(this, other);
    }

    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).base = (*other).base;
        (*this).size = (*other).size;
        unique_ptr::assign_move::<(), (), ()>(&raw mut (*this).page_allocator, &raw mut (*other).page_allocator);
        VirtualMemory::assign_move(&raw mut (*this).reservation, &raw mut (*other).reservation);
        (*other).base = NULL_ADDRESS;
        (*other).size = 0;
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    /// A number of attempts is made to try to reserve a region that satisfies the
    /// constraints in params, but this may fail. The base address may be different
    /// than the one requested.
    /// If an existing reservation is provided, it will be used for this cage
    /// instead. The caller retains ownership of the reservation and is responsible
    /// for keeping the memory reserved during the lifetime of this object.
    pub unsafe fn init_reservation(
        this: *mut Self,
        params: *const ReservationParams,
        existing_reservation: AddressRegion,
    ) -> bool {
        rt::dcheck!(!VirtualMemory::is_reserved(&raw const (*this).reservation));
        let allocate_page_size = PageAllocator::allocate_page_size((*params).page_allocator);
        check!(
            is_aligned((*params).reservation_size, allocate_page_size),
            c"IsAligned(params.reservation_size, allocate_page_size)"
        );
        check!((*params).base_alignment == ReservationParams::ANY_BASE_ALIGNMENT || is_aligned((*params).base_alignment, allocate_page_size), c"params.base_alignment == ReservationParams::kAnyBaseAlignment || IsAligned(params.base_alignment, allocate_page_size)");
        if !existing_reservation.is_empty() {
            check_eq_3!(
                existing_reservation.size(),
                (*params).reservation_size,
                c"existing_reservation.size() == params.reservation_size"
            );
            check!((*params).base_alignment == ReservationParams::ANY_BASE_ALIGNMENT || is_aligned(existing_reservation.begin(), (*params).base_alignment), c"params.base_alignment == ReservationParams::kAnyBaseAlignment || IsAligned(existing_reservation.begin(), params.base_alignment)");
            VirtualMemory::assign_move(
                &raw mut (*this).reservation,
                &mut rt::scoped(VirtualMemory::new(
                    (*params).page_allocator,
                    existing_reservation.begin(),
                    existing_reservation.size(),
                ))
                .0,
            );
            (*this).base = VirtualMemory::address(&raw const (*this).reservation);
        } else {
            let hint = (*params).requested_start_hint;
            // Require the hint to be properly aligned because here it's not clear
            // anymore whether it should be rounded up or down.
            check!(is_aligned(hint, (*params).base_alignment), c"IsAligned(hint, params.base_alignment)");
            rt::object!(
                reservation = VirtualMemory::construct_with_page_allocator(
                    (*params).page_allocator,
                    (*params).reservation_size,
                    PageAllocatorAllocationHint::new().with_address(hint as *mut rt::c_void),
                    (*params).base_alignment,
                    (*params).permissions
                )
            );
            // The virtual memory reservation fails only due to OOM.
            if !VirtualMemory::is_reserved(reservation) {
                return false;
            }
            VirtualMemory::assign_move(&raw mut (*this).reservation, reservation);
            (*this).base = VirtualMemory::address(&raw const (*this).reservation);
            check_eq_3!(
                VirtualMemory::size(&raw const (*this).reservation),
                (*params).reservation_size,
                c"reservation_.size() == params.reservation_size"
            );
        }
        let _cmp = cmp_ne_impl_usize((*this).base, NULL_ADDRESS);
        rt::check!(_cmp, v8_fatal, c"base_ != kNullAddress");
        check!(is_aligned((*this).base, (*params).base_alignment), c"IsAligned(base_, params.base_alignment)");
        let allocatable_base = round_up_usize((*this).base, (*params).page_size as isize);
        let allocatable_size = round_down_usize(
            (*params).reservation_size.wrapping_sub(allocatable_base.wrapping_sub((*this).base)),
            (*params).page_size as isize,
        );
        (*this).size = allocatable_base.wrapping_add(allocatable_size).wrapping_sub((*this).base);
        unique_ptr::assign_move::<(), (), ()>(
            &raw mut (*this).page_allocator,
            &mut rt::scoped(make_unique_bounded_page_allocator(
                (*params).page_allocator,
                allocatable_base,
                allocatable_size,
                (*params).page_size,
                (*params).page_initialization_mode,
                (*params).page_freeing_mode,
            ))
            .0,
        );
        true
    }

    pub unsafe fn free(this: *mut Self) {
        if Self::is_reserved(this) {
            (*this).base = NULL_ADDRESS;
            (*this).size = 0;
            unique_ptr::<BoundedPageAllocator, default_delete<BoundedPageAllocator>>::reset_ptr::<(), (), ()>(
                &raw mut (*this).page_allocator,
                ptr::null_mut(),
            );
            VirtualMemory::free(&raw mut (*this).reservation);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/utils/allocation.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
