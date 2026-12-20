// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/code-memory-access-inl.h, src/common/code-memory-access.cc, src/common/code-memory-access.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::Construct;
use crate::include::v8_platform::{
    PageAllocatorPermission, PageAllocatorVtable, PagePermissions, ThreadIsolatedAllocator,
    ThreadIsolatedAllocatorVtable,
};
use crate::lib::functional::less;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{
    MapJitAllocation, MapJitPage, UpperBound, __map_const_iterator, __map_iterator, eq, eq_tree_const_iterator, map, ne,
};
use crate::lib::optional::{
    OptionalJitPageReference, OptionalMoveBaseJitPageReference, OptionalMoveBaseRwxMemoryWriteScope,
    OptionalMutexGuard, OptionalStorageBaseJitPageReference, optional, optional_2,
};
use crate::lib::tree::{
    TreeConstIteratorUsizeValueTypeJitAllocation, TreeConstIteratorUsizeValueTypeJitPage, TreeIteratorJitAllocation,
    TreeIteratorJitPage, TreeNodeJitAllocation, TreeNodeJitPage, __tree_const_iterator, __tree_node,
};
use crate::lib::utility::pair;
use crate::lib::vector::VectorElementOfImplCorpusTypeAllocator;
use crate::opaque::__value_type;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{
    check, check_eq_3, check_ge_2, check_gt_2, check_le, check_not_null, cmp_eq_impl_10, cmp_eq_impl_13,
    cmp_ge_impl_i32, v8_fatal,
};
use crate::src::base::platform::memory_protection_key::{MemoryProtectionKey, MemoryProtectionKeyPermission};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::common::globals::{CLEARED_FREE_MEMORY_VALUE, RelaxedStoreTag, WasmCodePointer};
#[cfg(feature = "v8")]
use crate::src::base::memory::{memory, write_unaligned_value};
#[cfg(feature = "v8")]
use crate::src::common::ptr_compr::{TrustedCage, V8HeapCompressionSchemeImpl};
#[cfg(feature = "v8")]
use crate::src::copies::base::logging::{cmp_eq_impl_jit_allocation_type, cmp_ne_impl_usize};
#[cfg(feature = "v8")]
use crate::src::copies::common::code_memory_access::allocation_is_behind_range;
#[cfg(feature = "v8")]
use crate::src::flags::flags::V8_FLAGS;
#[cfg(feature = "v8")]
use crate::src::libplatform::default_thread_isolated_allocator::DefaultThreadIsolatedAllocator;
#[cfg(feature = "v8")]
use crate::src::objects::compressed_slots::CompressedObjectSlot;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instruction_stream::InstructionStream;
#[cfg(feature = "v8")]
use crate::src::objects::slots::memset_tagged_slot_base;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedMaybeObject, TaggedObject, TaggedSmi};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_field::{RelaxedStore, TaggedField};
#[cfg(feature = "v8")]
use crate::src::utils::allocation::get_platform_page_allocator;
#[cfg(feature = "v8")]
use crate::src::utils::memcopy::copy_bytes;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTable, get_process_wide_wasm_code_pointer_table};

/// This scope is a wrapper for APRR/MAP_JIT machinery on MacOS on ARM64
/// ("Apple M1"/Apple Silicon) or Intel PKU (aka. memory protection keys)
/// with respective low-level semantics.
///
/// The semantics on MacOS on ARM64 is the following:
/// The scope switches permissions between writable and executable for all the
/// pages allocated with RWX permissions. Only current thread is affected.
/// This achieves "real" W^X and it's fast (see pthread_jit_write_protect_np()
/// for details).
/// By default it is assumed that the state is executable.
/// It's also assumed that the process has the "com.apple.security.cs.allow-jit"
/// entitlement.
///
/// The semantics on Intel with PKU support is the following:
/// When Intel PKU is available, the scope switches the protection key's
/// permission between writable and not writable. The executable permission
/// cannot be retracted with PKU. That is, this "only" achieves write
/// protection, but is similarly thread-local and fast.
///
/// On other platforms the scope is a no-op and thus it's allowed to be used.
///
/// The scope is reentrant and thread safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RwxMemoryWriteScope {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
impl rt::Destroy for RwxMemoryWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RwxMemoryWriteScope) { RwxMemoryWriteScope::destroy(this) }
}

/// The ThreadIsolation API is used to protect executable memory using per-thread
/// memory permissions and perform validation for any writes into it.
///
/// It keeps metadata about all JIT regions in write-protected memory and will
/// use it to validate that the writes are safe from a CFI perspective.
/// Its tasks are:
/// * track JIT pages and allocations and check for validity
/// * check for dangling pointers on the shadow stack (not implemented)
/// * validate code writes like code creation, relocation, etc. (not implemented)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolation {
    pub _empty: u8,
}
const _: () = assert!(size_of::<TrustedData>() == 0x1000);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JitAllocationType {
    InstructionStream,
    WasmCode,
    WasmJumpTable,
    WasmFarJumpTable,
    WasmLazyCompileTable,
}

/// A std::allocator implementation that wraps the ThreadIsolated allocator.
/// This is needed to create STL containers backed by ThreadIsolated memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIsolationStlAllocator<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> ThreadIsolationStlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut __tree_node<__value_type<usize, T>, pair<usize, T>> {
        if ThreadIsolation::enabled() {
            let object = ThreadIsolation::allocator();
            DefaultThreadIsolatedAllocator::allocate(
                object as *mut DefaultThreadIsolatedAllocator,
                n.wrapping_mul(size_of::<__tree_node<__value_type<usize, T>, pair<usize, T>>>()),
            ) as *mut __tree_node<__value_type<usize, T>, pair<usize, T>>
        } else {
            rt::operator_new(n.wrapping_mul(size_of::<__tree_node<__value_type<usize, T>, pair<usize, T>>>()))
                as *mut __tree_node<__value_type<usize, T>, pair<usize, T>>
        }
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, ptr: *mut __tree_node<__value_type<usize, T>, pair<usize, T>>, n: usize) {
        if ThreadIsolation::enabled() {
            let object = ThreadIsolation::allocator();
            DefaultThreadIsolatedAllocator::free(object as *mut DefaultThreadIsolatedAllocator, ptr as *mut rt::c_void);
        } else {
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitAllocation {
    pub size: usize,
    pub type_: JitAllocationType,
}

impl JitAllocation {
    #[inline]
    pub unsafe fn new(size: usize, type_: JitAllocationType) -> Self { Self { size, type_ } }

    #[inline]
    pub unsafe fn size(self) -> usize { self.size }

    #[inline]
    pub unsafe fn type_(self) -> JitAllocationType { self.type_ }
}

/// All accesses to the JitPage go through the JitPageReference class, which
/// will guard it against concurrent access.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitPageReference {
    pub page_lock: LockGuard<Mutex>,
    pub jit_page: *mut JitPage,
    /// We get the address from the key of the map when we do a JitPage lookup.
    /// We can save some memory by storing it as part of the reference instead.
    pub address: usize,
}

impl JitPageReference {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            page_lock: LockGuard::<Mutex>::new_move(&raw mut (*p1).page_lock),
            jit_page: (*p1).jit_page,
            address: (*p1).address,
        }
    }

    #[inline]
    pub unsafe fn address(this: *const Self) -> usize { (*this).address }

    #[inline]
    pub unsafe fn end(this: *const Self) -> usize { Self::address(this).wrapping_add(Self::size(this)) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        MapJitAllocation::empty(&raw const (*(*this).jit_page).allocations)
    }

    #[inline]
    pub unsafe fn jit_page(this: *mut Self) -> *mut JitPage { (*this).jit_page }
}

impl rt::Destroy for JitPageReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut JitPageReference) { JitPageReference::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitPage {
    pub mutex: Mutex,
    pub allocations: MapJitAllocation,
    pub size: usize,
}

impl JitPage {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, size: usize) {
        Mutex::construct(&raw mut (*this).mutex);
        MapJitAllocation::construct(&raw mut (*this).allocations);
        (*this).size = size;
    }
}

/// The TrustedData needs to be page aligned so that we can protect it using
/// per-thread memory permissions (e.g. pkeys on x64).
#[repr(C, align(4096))]
#[derive(Clone, Copy)]
pub struct TrustedData {
    pub allocator: *mut ThreadIsolatedAllocator,
    pub pkey: i32,
    pub jit_pages_mutex: *mut Mutex,
    pub jit_pages: *mut MapJitPage,
    pub initialized: bool,
}

impl ThreadIsolation {
    #[inline]
    pub unsafe fn pkey() -> i32 { (*TRUSTED_DATA.p()).pkey }

    #[inline]
    pub unsafe fn pkey_is_available() -> bool { (*TRUSTED_DATA.p()).pkey != -1 }

    #[inline]
    pub unsafe fn initialized() -> bool { (*TRUSTED_DATA.p()).initialized }
}

impl JitPageReference {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LockGuard::<Mutex>::destroy(&raw mut (*this).page_lock); }
}

impl ThreadIsolation {
    #[inline]
    pub unsafe fn allocator() -> *mut ThreadIsolatedAllocator { (*TRUSTED_DATA.p()).allocator }
}

impl TrustedData {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).allocator = std::ptr::null_mut::<ThreadIsolatedAllocator>();
        (*this).pkey = -1;
        (*this).initialized = false;
    }
}

pub type ThreadIsolationStlAllocatorJitAllocation = ThreadIsolationStlAllocator<pair<usize, JitAllocation>>;

pub type ThreadIsolationStlAllocatorJitPage = ThreadIsolationStlAllocator<pair<usize, *mut JitPage>>;

pub trait New<T, _Up>: Sized {
    unsafe fn new(p1: T) -> Self;
}

#[cfg(feature = "v8")]
impl New<ThreadIsolationStlAllocator<TreeNodeJitAllocation>, TreeNodeJitAllocation>
    for ThreadIsolationStlAllocatorJitAllocation
{
    #[inline(always)]
    unsafe fn new(p1: ThreadIsolationStlAllocator<TreeNodeJitAllocation>) -> Self {
        ThreadIsolationStlAllocatorJitAllocation::new(p1)
    }
}

pub trait Allocate<T>: Sized {
    unsafe fn allocate(this: *mut Self, __n: usize) -> *mut T;
}

#[cfg(feature = "v8")]
impl<T: Copy> Allocate<__tree_node<__value_type<usize, T>, pair<usize, T>>>
    for ThreadIsolationStlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>
{
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, n: usize) -> *mut __tree_node<__value_type<usize, T>, pair<usize, T>> {
        ThreadIsolationStlAllocator::<__tree_node<__value_type<usize, T>, pair<usize, T>>>::allocate(this, n)
    }
}

pub trait Deallocate<T>: Sized {
    unsafe fn deallocate(this: *mut Self, __p: *mut T, __n: usize);
}

#[cfg(feature = "v8")]
impl<T: Copy> Deallocate<__tree_node<__value_type<usize, T>, pair<usize, T>>>
    for ThreadIsolationStlAllocator<__tree_node<__value_type<usize, T>, pair<usize, T>>>
{
    #[inline(always)]
    unsafe fn deallocate(this: *mut Self, ptr: *mut __tree_node<__value_type<usize, T>, pair<usize, T>>, n: usize) {
        ThreadIsolationStlAllocator::<__tree_node<__value_type<usize, T>, pair<usize, T>>>::deallocate(this, ptr, n)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for JitPageReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { JitPageReference::destroy(this) }
}

#[cfg(feature = "v8")]
impl modules_fuzztest::New<*mut JitPageReference, false, (), (), (), false> for JitPageReference {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { JitPageReference::new_move(p1) }
}

/// A scope class that temporarily makes the JitAllocation writable. All writes
/// to executable memory should go through this object since it adds validation
/// that the writes are safe for CFI.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableJitAllocation {
    pub address: usize,
    /// TODO(sroettger): we can move the memory write scopes into the Write*
    /// functions in debug builds. This would allow us to ensure that all writes
    /// go through this object.
    /// The scope and page reference are optional in case we're creating a
    /// WritableJitAllocation for off-heap memory. See for_non_executable_memory
    /// above.
    pub write_scope: optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>,
    pub page_ref: optional_2<JitPageReference, OptionalMoveBaseJitPageReference>,
    pub allocation: JitAllocation,
    pub enforce_write_api: bool,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JitAllocationSource {
    Register,
    Lookup,
}

#[cfg(feature = "v8")]
impl WritableJitAllocation {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).allocation.size() }
}

#[cfg(feature = "v8")]
impl rt::Destroy for WritableJitAllocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableJitAllocation) { WritableJitAllocation::destroy(this) }
}

/// Similar to the WritableJitAllocation, all writes to free space should go
/// through this object since it adds validation that the writes are safe for
/// CFI.
/// For convenience, it can also be used for writes to non-executable memory for
/// which it will skip the CFI checks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableFreeSpace {
    pub address: usize,
    pub size: i32,
    pub executable: bool,
}

impl WritableFreeSpace {
    #[inline]
    pub unsafe fn address(this: *const Self) -> usize { (*this).address }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).size }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableJitPage {
    pub write_scope: RwxMemoryWriteScope,
    pub page_ref: JitPageReference,
}

impl WritableJitPage {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { JitPageReference::empty(&raw const (*this).page_ref) }
}

#[cfg(feature = "v8")]
impl rt::Destroy for WritableJitPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableJitPage) { WritableJitPage::destroy(this) }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableJumpTablePair {
    /// The WritableJitAllocation objects need to come before the write scope since
    /// we rely on the destructors to reset the write permissions in the right
    /// order when enforcing the write API in debug mode.
    pub writable_jump_table: WritableJitAllocation,
    pub writable_far_jump_table: WritableJitAllocation,
    pub write_scope: RwxMemoryWriteScope,
    pub jump_table_pages: OptionalJitPageReference,
}

/// This constructor is only used for testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForTestingTag {
    pub _empty: u8,
}

#[cfg(feature = "v8")]
impl WritableJumpTablePair {
    #[inline]
    pub unsafe fn jump_table(this: *mut Self) -> *mut WritableJitAllocation { &raw mut (*this).writable_jump_table }

    #[inline]
    pub unsafe fn far_jump_table(this: *mut Self) -> *mut WritableJitAllocation {
        &raw mut (*this).writable_far_jump_table
    }
}

#[cfg(feature = "v8")]
impl rt::Destroy for WritableJumpTablePair {
    #[inline(always)]
    unsafe fn destroy(this: *mut WritableJumpTablePair) { WritableJumpTablePair::destroy(this) }
}

/// This class is a no-op version of the RwxMemoryWriteScope class above.
/// It's used as a target type for other scope type definitions when a no-op
/// semantics is required.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NopRwxMemoryWriteScope {
    pub _empty: u8,
}

impl NopRwxMemoryWriteScope {
    #[inline(always)]
    pub unsafe fn new(comment: *const i8) -> Self { Self { _empty: 0 } }
}

impl New_2 for NopRwxMemoryWriteScope {
    #[inline(always)]
    unsafe fn new(comment: *const i8) -> Self { NopRwxMemoryWriteScope::new(comment) }
}

/// Same as the RwxMemoryWriteScope but without inlining the code.
/// This is a workaround for component build issue (crbug/1316800), when
/// a thread_local value can't be properly exported.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RwxMemoryWriteScopeForTesting {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for RwxMemoryWriteScopeForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut RwxMemoryWriteScopeForTesting) { RwxMemoryWriteScopeForTesting::destroy(this) }
}

pub trait New_2: Sized {
    unsafe fn new(comment: *const i8) -> Self;
}

impl RwxMemoryWriteScope {
    // Include the non-inl header before the rest of the headers.

    /// The comment argument is used only for ensuring that explanation about why
    /// the scope is needed is given at particular use case.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn new(comment: *const i8) -> Self {
        let this = Self { _empty: 0 };
        if !(*V8_FLAGS.p()).jitless.to_bool() || (*V8_FLAGS.p()).force_memory_protection_keys.to_bool() {
            Self::set_writable();
        }
        this
    }
}

#[cfg(feature = "v8")]
impl New_2 for RwxMemoryWriteScope {
    #[inline(always)]
    unsafe fn new(comment: *const i8) -> Self { RwxMemoryWriteScope::new(comment) }
}

impl RwxMemoryWriteScope {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*V8_FLAGS.p()).jitless.to_bool() || (*V8_FLAGS.p()).force_memory_protection_keys.to_bool() {
            Self::set_executable();
        }
    }
}

#[cfg(feature = "v8")]
impl Destroy<(), (), (), 0, 0, 0> for RwxMemoryWriteScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RwxMemoryWriteScope::destroy(this) }
}

#[cfg(feature = "v8")]
impl WritableJitAllocation {
    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::destroy(&raw mut (*this).page_ref);
        optional_2::<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>::destroy(&raw mut (*this).write_scope);
    }

    #[inline(always)]
    pub unsafe fn construct(
        this: *mut Self,
        addr: usize,
        size: usize,
        type_: JitAllocationType,
        source: JitAllocationSource,
        enforce_write_api: bool,
    ) {
        (*this).address = addr;
        (*this).write_scope = optional_2::<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>::with_v(
            rt::literal(b"WritableJitAllocation\0"),
        );
        (*this).page_ref = {
            rt::temp!(t, JitPageReference);
            ThreadIsolation::lookup_jit_page(t.p(), addr, size);
            optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::from_v(t.live())
        };
        (*this).allocation = *if matches!(source, JitAllocationSource::Register) {
            JitPageReference::register_allocation(
                optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::arrow_mut_2(
                    &raw mut (*this).page_ref,
                ),
                addr,
                size,
                type_,
            )
        } else {
            JitPageReference::lookup_allocation(
                optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::arrow_mut_2(
                    &raw mut (*this).page_ref,
                ),
                addr,
                size,
                type_,
            )
        };
        (*this).enforce_write_api = enforce_write_api;
        // Suppress -Wunused-private-field warning.
    }

    /// Used for non-executable memory.
    #[inline(always)]
    pub unsafe fn with_type(addr: usize, size: usize, type_: JitAllocationType, enforce_write_api: bool) -> Self {
        Self {
            address: addr,
            write_scope: optional_2::<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>::new(),
            page_ref: optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::new(),
            allocation: JitAllocation::new(size, type_),
            enforce_write_api,
        }
    }

    /// WritableJitAllocations are used during reloc iteration. But in some
    /// cases, we relocate code off-heap, e.g. when growing AssemblerBuffers.
    /// This function creates a WritableJitAllocation that doesn't unlock the
    /// executable memory.
    #[inline(always)]
    pub unsafe fn for_non_executable_memory(ret: *mut Self, addr: usize, size: usize, type_: JitAllocationType) {
        *ret = Self::with_type(addr, size, type_, false);
    }

    /// Used for patchable baseline JIT.
    #[inline(always)]
    pub unsafe fn new(addr: usize, size: usize) -> Self {
        Self {
            address: addr,
            write_scope: optional_2::<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>::with_v(rt::literal(
                b"WritableJitAllocation\0",
            )),
            page_ref: optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::new(),
            allocation: JitAllocation::new(size, JitAllocationType::InstructionStream),
            enforce_write_api: false,
        }
    }

    #[inline(always)]
    pub unsafe fn for_patchable_baseline_jit(ret: *mut Self, addr: usize, size: usize) { *ret = Self::new(addr, size); }

    /// In DEBUG mode, we only make RWX memory writable during the write operations
    /// themselves to ensure that all writes go through this object.
    /// This function returns a write scope that can be used for these writes.
    #[inline(always)]
    pub unsafe fn write_scope_for_api_enforcement(
        ret: *mut optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>,
        this: *const Self,
    ) {
        *ret = optional_2::<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>::new();
    }
}

#[cfg(feature = "v8")]
impl WritableJumpTablePair {
    #[inline(always)]
    pub unsafe fn construct(
        this: *mut Self,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
    ) {
        (*this).writable_jump_table = WritableJitAllocation::with_type(
            jump_table_address,
            jump_table_size,
            JitAllocationType::WasmJumpTable,
            true,
        );
        (*this).writable_far_jump_table = WritableJitAllocation::with_type(
            far_jump_table_address,
            far_jump_table_size,
            JitAllocationType::WasmFarJumpTable,
            true,
        );
        _ = RwxMemoryWriteScope::new(c"WritableJumpTablePair".as_ptr());
        (*this).jump_table_pages = {
            rt::temp!(t, pair<JitPageReference, JitPageReference>);
            ThreadIsolation::split_jit_pages(
                t.p(),
                far_jump_table_address,
                far_jump_table_size,
                jump_table_address,
                jump_table_size,
            );
            OptionalJitPageReference::from_v(t.live())
        };
        check!(JitPageReference::contains(&raw const (*OptionalJitPageReference::value_mut(&raw mut (*this).jump_table_pages)).second, jump_table_address, jump_table_size, JitAllocationType::WasmJumpTable), c"jump_table_pages_.value().second.Contains( jump_table_address, jump_table_size, ThreadIsolation::JitAllocationType::kWasmJumpTable)");
        check!(JitPageReference::contains(&raw const (*OptionalJitPageReference::value_mut(&raw mut (*this).jump_table_pages)).first, far_jump_table_address, far_jump_table_size, JitAllocationType::WasmFarJumpTable), c"jump_table_pages_.value().first.Contains( far_jump_table_address, far_jump_table_size, ThreadIsolation::JitAllocationType::kWasmFarJumpTable)");
    }
}

#[cfg(feature = "v8")]
impl WritableJitAllocation {
    #[inline(always)]
    pub unsafe fn write_protected_pointer_header_slot<T: Copy, T_2: Copy, const N: i32, const OFFSET: usize>(
        this: *mut Self,
        value: T,
        p2: RelaxedStoreTag,
    ) where
        TaggedField<T_2, N, V8HeapCompressionSchemeImpl<TrustedCage>>: RelaxedStore<T, OFFSET>,
    {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        <TaggedField<T_2, N, V8HeapCompressionSchemeImpl<TrustedCage>> as RelaxedStore<T, OFFSET>>::relaxed_store(
            HeapObject::from_address((*this).address),
            value,
        );
    }

    #[inline(always)]
    pub unsafe fn write_unaligned_value<T: Copy>(this: *mut Self, address: usize, value: T) {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        write_unaligned_value::<T>(address, value);
    }

    #[inline(always)]
    pub unsafe fn write_value<T: Copy>(this: *mut Self, address: usize, value: T) {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        *memory::<T>(address) = value;
    }

    /// copy_code and copy_data have the same implementation at the moment, but
    /// they will diverge once we implement validation.
    #[inline(always)]
    pub unsafe fn copy_code(this: *mut Self, dst_offset: usize, src: *const u8, num_bytes: usize) {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        copy_bytes::<u8>((*this).address.wrapping_add(dst_offset) as *mut u8, src, num_bytes);
    }

    #[inline(always)]
    pub unsafe fn copy_data(this: *mut Self, dst_offset: usize, src: *const u8, num_bytes: usize) {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        copy_bytes::<u8>((*this).address.wrapping_add(dst_offset) as *mut u8, src, num_bytes);
    }

    #[inline(always)]
    pub unsafe fn clear_bytes(this: *mut Self, offset: usize, len: usize) {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        rt::memset((*this).address.wrapping_add(offset) as *mut rt::c_void, 0i32, len);
    }
}

impl WritableJitPage {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) {
        JitPageReference::destroy(&raw mut (*this).page_ref);
        RwxMemoryWriteScope::destroy(&raw mut (*this).write_scope);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, addr: usize, size: usize) {
        _ = RwxMemoryWriteScope::new(c"WritableJitPage".as_ptr());
        ThreadIsolation::lookup_jit_page(&raw mut (*this).page_ref, addr, size);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn lookup_allocation_containing(ret: *mut WritableJitAllocation, this: *mut Self, addr: usize) {
        let pair = JitPageReference::allocation_containing(&raw mut (*this).page_ref, addr);
        *ret = WritableJitAllocation::with_type(pair.first, (*pair.second).size(), (*pair.second).type_(), false);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn free_range(ret: *mut WritableFreeSpace, this: *mut Self, addr: usize, size: usize) {
        JitPageReference::unregister_range(&raw mut (*this).page_ref, addr, size);
        *ret = WritableFreeSpace::new(addr, size, true);
    }
}

impl WritableFreeSpace {
    /// This function can be used to create a WritableFreeSpace object for
    /// non-executable memory only, i.e. it won't perform CFI validation and
    /// doesn't unlock the code space.
    /// For executable memory, use the WritableJitPage::free_range function.
    #[inline(always)]
    pub unsafe fn for_non_executable_memory(ret: *mut Self, addr: usize, size: usize) {
        *ret = Self::new(addr, size, false);
    }

    #[inline(always)]
    pub unsafe fn new(addr: usize, size: usize, executable: bool) -> Self {
        Self { address: addr, size: size as i32, executable }
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn write_header_slot<const N: i32, const OFFSET: usize>(
        this: *const Self,
        value: TaggedSmi,
        p2: RelaxedStoreTag,
    ) {
        let object = HeapObject::from_address((*this).address);
        // TODO(v8:13355): add validation before the write.
        <TaggedField<Smi, N>>::relaxed_store_smi::<OFFSET>(object, value);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn clear_tagged<const OFFSET: usize>(this: *const Self, count: usize) {
        let start = (*this).address.wrapping_add(OFFSET);
        // TODO(v8:13355): add validation before the write.
        memset_tagged_slot_base::<CompressedObjectSlot>(
            CompressedObjectSlot::new(start).base,
            TaggedMaybeObject::from_tagged_object(TaggedObject::with_o(CLEARED_FREE_MEMORY_VALUE)),
            count,
        );
    }
}

impl RwxMemoryWriteScope {
    /// Returns true if current configuration supports fast write-protection of
    /// executable pages.
    #[inline(always)]
    pub unsafe fn is_supported() -> bool {
        const { assert!(MemoryProtectionKey::NO_MEMORY_PROTECTION_KEY == -1) };
        ThreadIsolation::pkey_is_available()
    }

    /// {set_writable} and {set_executable} implicitly enters/exits the scope.
    /// These methods are exposed only for the purpose of implementing other
    /// scope classes that affect executable pages permissions.
    #[inline(always)]
    pub unsafe fn set_writable() {
        if !Self::is_supported() {
            return;
        }
        MemoryProtectionKey::set_permissions_for_key(
            ThreadIsolation::pkey(),
            MemoryProtectionKeyPermission::NoRestrictions,
        );
    }

    #[inline(always)]
    pub unsafe fn set_executable() {
        if !Self::is_supported() {
            return;
        }
        MemoryProtectionKey::set_permissions_for_key(
            ThreadIsolation::pkey(),
            MemoryProtectionKeyPermission::DisableWrite,
        );
    }
}

pub static TRUSTED_DATA: rt::Global<TrustedData> = rt::Global::zeroed();

pub unsafe fn start_trusted_data() { TrustedData::construct(TRUSTED_DATA.p()); }

impl RwxMemoryWriteScope {
    pub unsafe fn memory_protection_key() -> i32 { ThreadIsolation::pkey() }

    pub unsafe fn is_pku_writable() -> bool {
        matches!(
            MemoryProtectionKey::get_key_permission(ThreadIsolation::pkey()),
            MemoryProtectionKeyPermission::NoRestrictions
        )
    }
}

impl RwxMemoryWriteScopeForTesting {
    #[cfg(feature = "v8")]
    pub unsafe fn construct(this: *mut Self) { _ = RwxMemoryWriteScope::new(c"For Testing".as_ptr()); }

    #[cfg(feature = "v8")]
    pub unsafe fn destroy(this: *mut Self) { RwxMemoryWriteScope::destroy(this as *mut RwxMemoryWriteScope); }
}

impl ThreadIsolation {
    pub unsafe fn enabled() -> bool { !Self::allocator().is_null() }

    /// Allocate and construct C++ objects using memory backed by the
    /// ThreadIsolated allocator.
    #[cfg(feature = "v8")]
    pub unsafe fn construct_new<T: Copy>(ptr: *mut *mut T)
    where
        T: Construct,
    {
        if Self::enabled() {
            let object = (*TRUSTED_DATA.p()).allocator;
            *ptr =
                DefaultThreadIsolatedAllocator::allocate(object as *mut DefaultThreadIsolatedAllocator, size_of::<T>())
                    as *mut T;
            if (*ptr).is_null() {
                return;
            }
            <T as Construct>::construct(*ptr);
        } else {
            let p = rt::operator_new(size_of::<T>()) as *mut T;
            <T as Construct>::construct(p);
            *ptr = p;
        }
    }

    #[cfg(feature = "v8")]
    pub unsafe fn delete<T: Copy>(ptr: *mut T)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if Self::enabled() {
            <T as Destroy<(), (), (), 0, 0, 0>>::destroy(ptr);
            let object = (*TRUSTED_DATA.p()).allocator;
            DefaultThreadIsolatedAllocator::free(object as *mut DefaultThreadIsolatedAllocator, ptr as *mut rt::c_void);
        } else if !ptr.is_null() {
            <T as Destroy<(), (), (), 0, 0, 0>>::destroy(ptr);
            rt::operator_delete(ptr as *mut rt::c_void);
        }
    }

    #[cfg(feature = "v8")]
    pub unsafe fn initialize(thread_isolated_allocator: *mut ThreadIsolatedAllocator) {
        (*TRUSTED_DATA.p()).initialized = true;
        let mut enable = !thread_isolated_allocator.is_null();
        if (*V8_FLAGS.p()).jitless.to_bool() {
            enable = (*V8_FLAGS.p()).force_memory_protection_keys.to_bool();
        }
        if !(*V8_FLAGS.p()).memory_protection_keys.to_bool() || !MemoryProtectionKey::has_memory_protection_key_apis() {
            enable = false;
        }
        if enable {
            (*TRUSTED_DATA.p()).allocator = thread_isolated_allocator;
            let object = (*TRUSTED_DATA.p()).allocator as *const ThreadIsolatedAllocator;
            (*TRUSTED_DATA.p()).pkey = ((**(object as *const *const ThreadIsolatedAllocatorVtable)).pkey)(object);
            // We need to inform our MemoryProtectionKey class that there was an
            // externally-allocated pkey that we will be using. This is necessary for
            // signal handlers to have access to memory protected with this key. For
            // more details see https://crbug.com/416209124.
            MemoryProtectionKey::register_externally_allocated_key((*TRUSTED_DATA.p()).pkey);
        }
        {
            // We need to allocate the memory for jit page tracking even if we don't
            // enable the ThreadIsolation protections.
            let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Initialize thread isolation.".as_ptr()));
            Self::construct_new::<Mutex>(&raw mut (*TRUSTED_DATA.p()).jit_pages_mutex);
            Self::construct_new::<MapJitPage>(&raw mut (*TRUSTED_DATA.p()).jit_pages);
        }
        rt::check!(
            !(*V8_FLAGS.p()).force_memory_protection_keys.to_bool() || enable,
            v8_fatal,
            c"v8_flags.force_memory_protection_keys implies enable"
        );
        if !enable {
            return;
        }
        // Check that our compile time assumed page size that we use for padding was
        // large enough.
        let object = get_platform_page_allocator();
        let _cmp = cmp_ge_impl_i32::<usize>(
            0x1000,
            ((**(object as *const *const PageAllocatorVtable)).commit_page_size)(object),
        );
        rt::check!(_cmp, v8_fatal, c"0x1000 >= GetPlatformPageAllocator()->CommitPageSize()");
        // TODO(sroettger): make this immutable once there's OS support.
        let success = MemoryProtectionKey::set_permissions_and_key(
            AddressRegion::with_address(TRUSTED_DATA.p() as usize, size_of::<TrustedData>()),
            PagePermissions::Read,
            MemoryProtectionKey::DEFAULT_PROTECTION_KEY,
        );
        rt::check!(
            !(*V8_FLAGS.p()).force_memory_protection_keys.to_bool() || success,
            v8_fatal,
            c"v8_flags.force_memory_protection_keys implies success"
        );
    }

    #[cfg(feature = "v8")]
    pub unsafe fn tear_down() {
        check!(Self::initialized(), c"initialized()");
        if Self::enabled() {
            check!(MemoryProtectionKey::set_permissions_and_key(AddressRegion::with_address(TRUSTED_DATA.p() as usize, size_of::<TrustedData>()), PagePermissions::ReadWrite, MemoryProtectionKey::DEFAULT_PROTECTION_KEY), c"base::MemoryProtectionKey::SetPermissionsAndKey( {reinterpret_cast<Address>(&trusted_data_), sizeof(trusted_data_)}, PagePermissions::kReadWrite, base::MemoryProtectionKey::kDefaultProtectionKey)");
        }
        check_not_null!((*TRUSTED_DATA.p()).jit_pages, c"(trusted_data_.jit_pages_) != nullptr");
        check!(MapJitPage::empty((*TRUSTED_DATA.p()).jit_pages), c"trusted_data_.jit_pages_->empty()");
        Self::delete_usize((*TRUSTED_DATA.p()).jit_pages);
        check_not_null!((*TRUSTED_DATA.p()).jit_pages_mutex, c"(trusted_data_.jit_pages_mutex_) != nullptr");
        Self::delete::<Mutex>((*TRUSTED_DATA.p()).jit_pages_mutex);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn lookup_jit_page_locked(ret: *mut JitPageReference, addr: usize, size: usize) {
        rt::object!(optional_2<JitPageReference, OptionalMoveBaseJitPageReference>, jit_page = Self::try_lookup_jit_page_locked(addr, size));
        check!(
            OptionalStorageBaseJitPageReference::has_value_2(&raw const (*jit_page).base.base.base.base.base),
            c"jit_page.has_value()"
        );
        *ret = JitPageReference::new_move(optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::value_mut(
            jit_page,
        ));
    }

    /// Lookup a JitPage that spans a given range. Note that JitPages are not
    /// required to align with OS pages. There are no minimum size requirements and
    /// we can split and merge them under the hood for performance optimizations.
    /// IOW, the returned JitPage is guaranteed to span the given range, but
    /// doesn't need to be the exact previously registered JitPage.
    #[cfg(feature = "v8")]
    pub unsafe fn lookup_jit_page(ret: *mut JitPageReference, addr: usize, size: usize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*TRUSTED_DATA.p()).jit_pages_mutex));
        Self::lookup_jit_page_locked(ret, addr, size);
    }

    /// Unlock a larger region. This allowsV us to lookup allocations in this
    /// region more quickly without switching the write permissions all the time.
    #[cfg(feature = "v8")]
    pub unsafe fn lookup_writable_jit_page(ret: *mut WritableJitPage, addr: usize, size: usize) {
        WritableJitPage::construct(ret, addr, size);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn try_lookup_jit_page(
        ret: *mut optional_2<JitPageReference, OptionalMoveBaseJitPageReference>,
        addr: usize,
        size: usize,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*TRUSTED_DATA.p()).jit_pages_mutex));
        Self::try_lookup_jit_page_locked(ret, addr, size);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn try_lookup_jit_page_without_blocking(
        ret: *mut optional_2<JitPageReference, OptionalMoveBaseJitPageReference>,
        addr: usize,
    ) {
        // Try to lock the pages mutex and the mutex of the page itself to prevent
        // potential deadlocks. The profiler can try to do a lookup from a signal
        // handler. If that signal handler runs while the thread locked one of these
        // mutexes, it would result in a deadlock.
        let mut guard = rt::room!(OptionalMutexGuard);
        LockGuard::<Mutex>::try_lock(&raw mut guard, (*TRUSTED_DATA.p()).jit_pages_mutex);
        let _guard = rt::guard(&raw mut guard);
        if !OptionalMutexGuard::to_bool(&raw const guard) {
            *ret = optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::new();
            return;
        }
        // upper_bound gives us an iterator to the position after address.
        let mut it = MapJitPage::upper_bound_usize((*TRUSTED_DATA.p()).jit_pages, &raw const addr);
        // The previous page should be the one we're looking for.
        if eq::<usize, *mut JitPage, TreeNodeJitPage>(it, MapJitPage::begin((*TRUSTED_DATA.p()).jit_pages)) {
            *ret = optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::new();
            return;
        }
        __map_iterator::<TreeIteratorJitPage>::post_dec(&raw mut it, 0);
        rt::object!(optional_2<JitPageReference, OptionalMoveBaseJitPageReference>, jit_page = JitPageReference::try_lock((*__map_iterator::<TreeIteratorJitPage>::arrow(&raw const it)).second, (*__map_iterator::<TreeIteratorJitPage>::arrow(&raw const it)).first));
        if !optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::to_bool(jit_page) {
            *ret = optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::new();
            return;
        }
        // If the address is not in the range of the jit page, return.
        if JitPageReference::end(optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::arrow_mut_2(
            jit_page,
        )) <= addr
        {
            *ret = optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::new();
            return;
        }
        optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::construct_move_optional_move_2(ret, jit_page);
    }

    /// The caller needs to hold a lock of the jit_pages_mutex
    #[cfg(feature = "v8")]
    pub unsafe fn try_lookup_jit_page_locked(
        ret: *mut optional_2<JitPageReference, OptionalMoveBaseJitPageReference>,
        addr: usize,
        size: usize,
    ) {
        let end = addr.wrapping_add(size);
        check_gt_2!(end, addr, c"end > addr");
        // upper_bound gives us an iterator to the position after address.
        let mut it = MapJitPage::upper_bound_usize((*TRUSTED_DATA.p()).jit_pages, &raw const addr);
        // The previous page should be the one we're looking for.
        if eq::<usize, *mut JitPage, TreeNodeJitPage>(it, MapJitPage::begin((*TRUSTED_DATA.p()).jit_pages)) {
            *ret = optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::new();
            return;
        }
        __map_iterator::<TreeIteratorJitPage>::post_dec(&raw mut it, 0);
        rt::object!(
            jit_page = JitPageReference::construct(
                (*__map_iterator::<TreeIteratorJitPage>::arrow(&raw const it)).second,
                (*__map_iterator::<TreeIteratorJitPage>::arrow(&raw const it)).first
            )
        );
        // If the address is not in the range of the jit page, return.
        if JitPageReference::end(jit_page) <= addr {
            *ret = optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::new();
            return;
        }
        if JitPageReference::end(jit_page) >= end {
            *ret = optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::from_v(jit_page);
            return;
        }
        // It's possible that the allocation spans multiple pages, merge them.
        let to_delete_start = *__map_iterator::<TreeIteratorJitPage>::inc(&raw mut it);
        while JitPageReference::end(jit_page) < end
            && ne::<usize, *mut JitPage, TreeNodeJitPage>(it, MapJitPage::end((*TRUSTED_DATA.p()).jit_pages))
        {
            {
                rt::object!(
                    next_page = JitPageReference::construct(
                        (*__map_iterator::<TreeIteratorJitPage>::arrow(&raw const it)).second,
                        (*__map_iterator::<TreeIteratorJitPage>::arrow(&raw const it)).first
                    )
                );
                check_eq_3!(
                    JitPageReference::address(next_page),
                    JitPageReference::end(jit_page),
                    c"next_page.Address() == jit_page.End()"
                );
                JitPageReference::merge(jit_page, next_page);
            }
            Self::delete::<JitPage>((*__map_iterator::<TreeIteratorJitPage>::arrow(&raw const it)).second);
            __map_iterator::<TreeIteratorJitPage>::post_inc(&raw mut it, 0);
        }
        MapJitPage::erase_with_l::<ThreadIsolationStlAllocator<TreeNodeJitPage>>(
            (*TRUSTED_DATA.p()).jit_pages,
            __map_const_iterator::<TreeConstIteratorUsizeValueTypeJitPage>::from___value_type_tree_iterator(
                to_delete_start,
            ),
            __map_const_iterator::<TreeConstIteratorUsizeValueTypeJitPage>::from___value_type_tree_iterator(it),
        );
        if JitPageReference::end(jit_page) < end {
            *ret = optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::new();
            return;
        }
        *ret = optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::from_v(jit_page);
    }
}

pub trait GetSize: Sized {
    unsafe fn get_size(allocation: Self) -> usize;
}

pub unsafe fn get_size(jit_page: *mut JitPage) -> usize {
    rt::temp!(t, JitPageReference);
    JitPageReference::construct(t.p(), jit_page, 0);
    JitPageReference::size(t.live())
}

impl GetSize for *mut JitPage {
    #[inline(always)]
    unsafe fn get_size(jit_page: Self) -> usize { get_size(jit_page) }
}

pub unsafe fn get_size_jit_allocation(allocation: JitAllocation) -> usize { allocation.size() }

impl GetSize for JitAllocation {
    #[inline(always)]
    unsafe fn get_size(allocation: Self) -> usize { get_size_jit_allocation(allocation) }
}

pub unsafe fn check_for_region_overlap<T: Copy>(
    map: *const map<usize, T, less<usize>, ThreadIsolationStlAllocator<pair<usize, T>>>,
    addr: usize,
    size: usize,
) where
    map<usize, T, less<usize>, ThreadIsolationStlAllocator<pair<usize, T>>>:
        UpperBound<usize, T, __tree_node<__value_type<usize, T>, pair<usize, T>>, ()>,
    T: GetSize,
{
    // The data is untrusted from the pov of CFI, so we check that there's no
    // overlaps with existing regions etc.
    check_ge_2!(addr.wrapping_add(size), addr, c"addr + size >= addr");
    // Find an entry in the map with key > addr
    let mut it = <map<usize, T, less<usize>, ThreadIsolationStlAllocator<pair<usize, T>>> as UpperBound<
        usize,
        T,
        __tree_node<__value_type<usize, T>, pair<usize, T>>,
        (),
    >>::upper_bound(map, &raw const addr);
    let is_begin = eq_tree_const_iterator::<usize, T, __tree_node<__value_type<usize, T>, pair<usize, T>>>(
        it,
        map::<usize, T, less<usize>, ThreadIsolationStlAllocator<pair<usize, T>>>::begin_const(map),
    );
    let is_end = eq_tree_const_iterator::<usize, T, __tree_node<__value_type<usize, T>, pair<usize, T>>>(
        it,
        map::<usize, T, less<usize>, ThreadIsolationStlAllocator<pair<usize, T>>>::end_const(map),
    );
    // Check for overlap with the next entry
    if !is_end {
        let next_addr = (*__map_const_iterator::<
            __tree_const_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>,
        >::arrow(&raw const it))
        .first;
        let offset = next_addr.wrapping_sub(addr);
        check_le!(size, offset, c"size <= offset");
    }
    // Check the previous entry for overlap
    if !is_begin {
        __map_const_iterator::<
            __tree_const_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>,
        >::post_dec(&raw mut it, 0);
        let prev_addr = (*__map_const_iterator::<
            __tree_const_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>,
        >::arrow(&raw const it))
        .first;
        let prev_entry = &raw const (*__map_const_iterator::<
            __tree_const_iterator<__value_type<usize, T>, *mut __tree_node<__value_type<usize, T>, pair<usize, T>>>,
        >::arrow(&raw const it))
        .second;
        let offset = addr.wrapping_sub(prev_addr);
        check_le!(<T as GetSize>::get_size(*prev_entry), offset, c"GetSize(prev_entry) <= offset");
    }
}

impl JitPageReference {
    pub unsafe fn construct(this: *mut Self, jit_page: *mut JitPage, address: usize) {
        (*this).page_lock = LockGuard::<Mutex>::new(&raw mut (*jit_page).mutex);
        (*this).jit_page = jit_page;
        (*this).address = address;
    }

    #[cfg(feature = "v8")]
    pub unsafe fn construct_with_page_lock(
        this: *mut Self,
        page_lock: *mut LockGuard<Mutex>,
        jit_page: *mut JitPage,
        address: usize,
    ) {
        (*this).page_lock = LockGuard::<Mutex>::new_move(page_lock);
        (*this).jit_page = jit_page;
        (*this).address = address;
    }

    #[cfg(feature = "v8")]
    pub unsafe fn try_lock(
        ret: *mut optional_2<Self, OptionalMoveBaseJitPageReference>,
        jit_page: *mut JitPage,
        address: usize,
    ) {
        let mut page_lock = rt::room!(OptionalMutexGuard);
        LockGuard::<Mutex>::try_lock(&raw mut page_lock, &raw mut (*jit_page).mutex);
        let _page_lock = rt::guard(&raw mut page_lock);
        if !OptionalMutexGuard::to_bool(&raw const page_lock) {
            *ret = optional_2::<Self, OptionalMoveBaseJitPageReference>::new();
            return;
        }
        *ret = {
            rt::temp!(t, Self);
            Self::construct_with_page_lock(t.p(), OptionalMutexGuard::deref_mut(&raw mut page_lock), jit_page, address);
            optional_2::<Self, OptionalMoveBaseJitPageReference>::from_v(t.live())
        };
    }
}

impl JitPage {
    #[cfg(feature = "v8")]
    pub unsafe fn destroy(this: *mut Self) {
        MapJitAllocation::destroy_4::<ThreadIsolationStlAllocator<TreeNodeJitAllocation>>(&raw mut (*this).allocations);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

#[cfg(feature = "v8")]
impl Destroy<(), (), (), 0, 0, 0> for JitPage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { JitPage::destroy(this) }
}

impl JitPageReference {
    pub unsafe fn size(this: *const Self) -> usize { (*(*this).jit_page).size }

    #[cfg(feature = "v8")]
    pub unsafe fn shrink(this: *mut Self, tail: *mut JitPage) {
        (*(*this).jit_page).size = (*(*this).jit_page).size.wrapping_sub((*tail).size);
        // Move all allocations that are out of bounds.
        let it = MapJitAllocation::lower_bound::<(), ()>(&raw mut (*(*this).jit_page).allocations, &Self::end(this));
        MapJitAllocation::insert_first::<__map_iterator<TreeIteratorJitAllocation>, (), ()>(
            &raw mut (*tail).allocations,
            it,
            MapJitAllocation::end(&raw mut (*(*this).jit_page).allocations),
        );
        MapJitAllocation::erase_with_l::<ThreadIsolationStlAllocator<TreeNodeJitAllocation>>(
            &raw mut (*(*this).jit_page).allocations,
            __map_const_iterator::<TreeConstIteratorUsizeValueTypeJitAllocation>::from___value_type_tree_iterator(it),
            __map_const_iterator::<TreeConstIteratorUsizeValueTypeJitAllocation>::from___value_type_tree_iterator(
                MapJitAllocation::end(&raw mut (*(*this).jit_page).allocations),
            ),
        );
    }

    pub unsafe fn expand(this: *mut Self, offset: usize) {
        (*(*this).jit_page).size = (*(*this).jit_page).size.wrapping_add(offset);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn merge(this: *mut Self, next: *mut Self) {
        (*(*this).jit_page).size = (*(*this).jit_page).size.wrapping_add((*(*next).jit_page).size);
        (*(*next).jit_page).size = 0;
        MapJitAllocation::merge(&raw mut (*(*this).jit_page).allocations, &raw mut (*(*next).jit_page).allocations);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn register_allocation(
        this: *mut Self,
        mut addr: usize,
        size: usize,
        type_: JitAllocationType,
    ) -> *mut JitAllocation {
        // The data is untrusted from the pov of CFI, so the checks are security
        // sensitive.
        check_ge_2!(addr, (*this).address, c"addr >= address_");
        let offset = addr.wrapping_sub((*this).address);
        let end_offset = offset.wrapping_add(size);
        check_gt_2!(end_offset, offset, c"end_offset > offset");
        check_gt_2!((*(*this).jit_page).size, offset, c"jit_page_->size_ > offset");
        check_ge_2!((*(*this).jit_page).size, end_offset, c"jit_page_->size_ >= end_offset");
        check_for_region_overlap::<JitAllocation>(&raw const (*(*this).jit_page).allocations, addr, size);
        &raw mut (*__map_iterator::<TreeIteratorJitAllocation>::arrow(
            &MapJitAllocation::emplace_2::<
                JitAllocation,
                *mut usize,
                JitAllocation,
                ThreadIsolationStlAllocator<TreeNodeJitAllocation>,
            >(
                &raw mut (*(*this).jit_page).allocations, &raw mut addr, &mut JitAllocation::new(size, type_)
            )
            .first,
        ))
        .second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn lookup_allocation(
        this: *mut Self,
        addr: usize,
        size: usize,
        type_: JitAllocationType,
    ) -> *mut JitAllocation {
        let it = MapJitAllocation::find(&raw mut (*(*this).jit_page).allocations, &raw const addr);
        let _cmp = cmp_ne_impl_usize(it, MapJitAllocation::end(&raw mut (*(*this).jit_page).allocations));
        rt::check!(_cmp, v8_fatal, c"it != jit_page_->allocations_.end()");
        check_eq_3!(
            (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).second.size(),
            size,
            c"it->second.Size() == size"
        );
        let _cmp = cmp_eq_impl_jit_allocation_type(
            (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).second.type_(),
            type_,
        );
        rt::check!(_cmp, v8_fatal, c"it->second.Type() == type");
        &raw mut (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).second
    }

    #[cfg(feature = "v8")]
    pub unsafe fn contains(this: *const Self, addr: usize, size: usize, type_: JitAllocationType) -> bool {
        let it = MapJitAllocation::find(&raw mut (*(*this).jit_page).allocations, &raw const addr);
        ne::<usize, JitAllocation, TreeNodeJitAllocation>(
            it,
            MapJitAllocation::end(&raw mut (*(*this).jit_page).allocations),
        ) && (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).second.size() == size
            && (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).second.type_() == type_
    }

    #[cfg(feature = "v8")]
    pub unsafe fn unregister_allocation(this: *mut Self, addr: usize) {
        // TODO(sroettger): check that the memory is not in use (scan shadow stacks).
        let _cmp = cmp_eq_impl_13::<usize, i32>(
            MapJitAllocation::erase_k_usize(&raw mut (*(*this).jit_page).allocations, &raw const addr),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"jit_page_->allocations_.erase(addr) == 1");
    }

    #[cfg(feature = "v8")]
    pub unsafe fn unregister_range(this: *mut Self, start: usize, size: usize) {
        let begin = MapJitAllocation::lower_bound::<(), ()>(&raw mut (*(*this).jit_page).allocations, &raw const start);
        let mut end = begin;
        while ne::<usize, JitAllocation, TreeNodeJitAllocation>(
            end,
            MapJitAllocation::end(&raw mut (*(*this).jit_page).allocations),
        ) && !allocation_is_behind_range(start, size, &raw const end)
        {
            __map_iterator::<TreeIteratorJitAllocation>::post_inc(&raw mut end, 0);
        }
        // TODO(sroettger): check that the memory is not in use (scan shadow stacks).
        MapJitAllocation::erase_with_l::<ThreadIsolationStlAllocator<TreeNodeJitAllocation>>(
            &raw mut (*(*this).jit_page).allocations,
            __map_const_iterator::<TreeConstIteratorUsizeValueTypeJitAllocation>::from___value_type_tree_iterator(
                begin,
            ),
            __map_const_iterator::<TreeConstIteratorUsizeValueTypeJitAllocation>::from___value_type_tree_iterator(end),
        );
    }

    #[cfg(feature = "v8")]
    pub unsafe fn unregister_allocations_except(
        this: *mut Self,
        start: usize,
        size: usize,
        keep: *const VectorElementOfImplCorpusTypeAllocator,
    ) {
        // TODO(sroettger): check that the page is not in use (scan shadow stacks).
        rt::object!(keep_allocations = MapJitAllocation::construct());
        let mut keep_before =
            MapJitAllocation::lower_bound::<(), ()>(&raw mut (*(*this).jit_page).allocations, &raw const start);
        let keep_after = MapJitAllocation::lower_bound::<(), ()>(
            &raw mut (*(*this).jit_page).allocations,
            &start.wrapping_add(size),
        );
        // keep all allocations before the start address.
        if ne::<usize, JitAllocation, TreeNodeJitAllocation>(
            keep_before,
            MapJitAllocation::begin(&raw mut (*(*this).jit_page).allocations),
        ) {
            __map_iterator::<TreeIteratorJitAllocation>::post_dec(&raw mut keep_before, 0);
            MapJitAllocation::insert_first::<__map_iterator<TreeIteratorJitAllocation>, (), ()>(
                keep_allocations,
                MapJitAllocation::begin(&raw mut (*(*this).jit_page).allocations),
                keep_before,
            );
        }
        // from the start address, keep only allocations passed in the vector
        let mut keep_iterator = VectorElementOfImplCorpusTypeAllocator::begin_const(keep);
        let mut it = keep_before;
        while ne::<usize, JitAllocation, TreeNodeJitAllocation>(it, keep_after) {
            if eq_wrap_iter_wrap_iter::<usize>(keep_iterator, VectorElementOfImplCorpusTypeAllocator::end_const(keep)) {
                break;
            }
            if (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).first == *keep_iterator.deref() {
                MapJitAllocation::emplace_hint::<*const usize, *const usize, *mut JitAllocation>(keep_allocations, __map_const_iterator::<TreeConstIteratorUsizeValueTypeJitAllocation>::from___value_type_tree_iterator(MapJitAllocation::end(keep_allocations)), &raw const (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).first, &raw mut (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).second);
                __wrap_iter::<*const usize>::post_inc(&raw mut keep_iterator, 0);
            }
            __map_iterator::<TreeIteratorJitAllocation>::post_inc(&raw mut it, 0);
        }
        let _cmp = cmp_eq_impl_10::<__wrap_iter<*const usize>, *const usize>(
            keep_iterator,
            VectorElementOfImplCorpusTypeAllocator::end_const(keep),
        );
        rt::check!(_cmp, v8_fatal, c"keep_iterator == keep.end()");
        // keep all allocations after the region
        MapJitAllocation::insert_first::<__map_iterator<TreeIteratorJitAllocation>, (), ()>(
            keep_allocations,
            keep_after,
            MapJitAllocation::end(&raw mut (*(*this).jit_page).allocations),
        );
        MapJitAllocation::swap(&raw mut (*(*this).jit_page).allocations, keep_allocations);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn start_of_allocation_at(
        this: *mut Self,
        inner_pointer: usize,
        type_: JitAllocationType,
    ) -> optional<usize> {
        let mut it =
            MapJitAllocation::upper_bound_usize_2(&raw mut (*(*this).jit_page).allocations, &raw const inner_pointer);
        if eq::<usize, JitAllocation, TreeNodeJitAllocation>(
            it,
            MapJitAllocation::begin(&raw mut (*(*this).jit_page).allocations),
        ) {
            return optional::<usize>::new_2();
        }
        __map_iterator::<TreeIteratorJitAllocation>::post_dec(&raw mut it, 0);
        let offset =
            inner_pointer.wrapping_sub((*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).first);
        if (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).second.size() <= offset
            || (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).second.type_() != type_
        {
            return optional::<usize>::new_2();
        }
        optional::from_v_2((*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).first)
    }

    #[cfg(feature = "v8")]
    pub unsafe fn allocation_containing(this: *mut Self, inner_pointer: usize) -> pair<usize, *mut JitAllocation> {
        let mut it =
            MapJitAllocation::upper_bound_usize_2(&raw mut (*(*this).jit_page).allocations, &raw const inner_pointer);
        let _cmp = cmp_ne_impl_usize(it, MapJitAllocation::begin(&raw mut (*(*this).jit_page).allocations));
        rt::check!(_cmp, v8_fatal, c"it != jit_page_->allocations_.begin()");
        __map_iterator::<TreeIteratorJitAllocation>::post_dec(&raw mut it, 0);
        let offset =
            inner_pointer.wrapping_sub((*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).first);
        check_gt_2!(
            (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).second.size(),
            offset,
            c"it->second.Size() > offset"
        );
        pair::with_t1(
            (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).first,
            &raw mut (*__map_iterator::<TreeIteratorJitAllocation>::arrow(&raw const it)).second,
        )
    }

    #[cfg(feature = "v8")]
    pub unsafe fn end_of_last_allocation(this: *mut Self) -> usize {
        if MapJitAllocation::empty(&raw const (*(*this).jit_page).allocations) {
            return (*this).address;
        }
        let last = MapJitAllocation::rbegin(&raw mut (*(*this).jit_page).allocations);
        (*last.arrow_2::<*mut pair<usize, JitAllocation>>())
            .first
            .wrapping_add((*last.arrow_2::<*mut pair<usize, JitAllocation>>()).second.size())
    }
}

impl ThreadIsolation {
    /// Register a new JIT region.
    #[cfg(feature = "v8")]
    pub unsafe fn register_jit_page(mut address: usize, mut size: usize) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Adding new executable memory.".as_ptr()));
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*TRUSTED_DATA.p()).jit_pages_mutex));
        check_for_region_overlap::<*mut JitPage>((*TRUSTED_DATA.p()).jit_pages, address, size);
        let mut jit_page = std::ptr::null_mut::<JitPage>();
        Self::construct_new_jit_page(&raw mut jit_page, &raw mut size);
        MapJitPage::emplace_2::<
            *mut JitPage,
            *mut usize,
            *mut *mut JitPage,
            ThreadIsolationStlAllocator<TreeNodeJitPage>,
        >((*TRUSTED_DATA.p()).jit_pages, &raw mut address, &raw mut jit_page);
    }

    /// Unregister a JIT region that is about to be unmpapped.
    #[cfg(feature = "v8")]
    pub unsafe fn unregister_jit_page(address: usize, mut size: usize) {
        // TODO(sroettger): merge the write scopes higher up.
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Removing executable memory.".as_ptr()));
        let to_delete: *mut JitPage;
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new((*TRUSTED_DATA.p()).jit_pages_mutex));
            rt::object!(JitPageReference, jit_page = Self::lookup_jit_page_locked(address, size));
            // We're merging jit pages together, so potentially split them back up
            // if we're only freeing a subrange.

            let mut to_free_end = address.wrapping_add(size);
            let jit_page_end = JitPageReference::address(jit_page).wrapping_add(JitPageReference::size(jit_page));
            if to_free_end < jit_page_end {
                // There's a tail after the page that we release. Shrink the page and
                // add the tail to the map.
                let mut tail_size = jit_page_end.wrapping_sub(to_free_end);
                let mut tail = std::ptr::null_mut::<JitPage>();
                Self::construct_new_jit_page(&raw mut tail, &raw mut tail_size);
                JitPageReference::shrink(jit_page, tail);
                MapJitPage::emplace_2::<
                    *mut JitPage,
                    *mut usize,
                    *mut *mut JitPage,
                    ThreadIsolationStlAllocator<TreeNodeJitPage>,
                >((*TRUSTED_DATA.p()).jit_pages, &raw mut to_free_end, &raw mut tail);
            }
            if address == JitPageReference::address(jit_page) {
                // We remove the start of the region, just remove it from the map.
                to_delete = JitPageReference::jit_page(jit_page);
                MapJitPage::erase_k_usize((*TRUSTED_DATA.p()).jit_pages, &raw const address);
            } else {
                // Otherwise, we need to shrink the region.
                let mut tail = std::ptr::null_mut::<JitPage>();
                Self::construct_new_jit_page(&raw mut tail, &raw mut size);
                JitPageReference::shrink(jit_page, tail);
                to_delete = tail;
            }
        }
        Self::delete::<JitPage>(to_delete);
    }

    /// Make a page executable. Needs to be registered first. Should only be called
    /// if enabled() is true.
    pub unsafe fn make_executable(address: usize, size: usize) -> bool {
        // TODO(sroettger): ensure that this can only happen at prcoess startup.

        MemoryProtectionKey::set_permissions_and_key(
            AddressRegion::with_address(address, size),
            PagePermissions::ReadWriteExecute,
            Self::pkey(),
        )
    }

    /// Register a new JIT allocation for tracking and return a writable reference
    /// to it. All writes should go through the returned WritableJitAllocation
    /// object since it will perform additional validation required for CFI.
    #[cfg(feature = "v8")]
    pub unsafe fn register_jit_allocation(
        ret: *mut WritableJitAllocation,
        obj: usize,
        size: usize,
        type_: JitAllocationType,
        enforce_write_api: bool,
    ) {
        WritableJitAllocation::construct(ret, obj, size, type_, JitAllocationSource::Register, enforce_write_api);
    }

    /// TODO(sroettger): remove this overwrite and use register_jit_allocation
    /// instead.
    #[cfg(feature = "v8")]
    pub unsafe fn register_instruction_stream_allocation(
        ret: *mut WritableJitAllocation,
        addr: usize,
        size: usize,
        enforce_write_api: bool,
    ) {
        Self::register_jit_allocation(ret, addr, size, JitAllocationType::InstructionStream, enforce_write_api);
    }

    /// Get writable reference to a previously registered allocation. All writes to
    /// executable memory need to go through one of these Writable* objects since
    /// this is where we perform CFI validation.
    /// If enforce_write_api is set, all writes to JIT memory need to go through
    /// this object.
    #[cfg(feature = "v8")]
    pub unsafe fn lookup_jit_allocation(
        ret: *mut WritableJitAllocation,
        addr: usize,
        size: usize,
        type_: JitAllocationType,
        enforce_write_api: bool,
    ) {
        WritableJitAllocation::construct(ret, addr, size, type_, JitAllocationSource::Lookup, enforce_write_api);
    }

    /// Register multiple consecutive allocations together.
    #[cfg(feature = "v8")]
    pub unsafe fn register_jit_allocations(
        mut start: usize,
        sizes: *const VectorElementOfImplCorpusTypeAllocator,
        type_: JitAllocationType,
    ) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Register bulk allocations.".as_ptr()));
        let mut total_size: usize = 0;
        for size in rt::values(
            VectorElementOfImplCorpusTypeAllocator::begin_const(sizes).__i,
            VectorElementOfImplCorpusTypeAllocator::end_const(sizes).__i,
        ) {
            total_size = total_size.wrapping_add(size);
        }
        let split_threshold: usize = 0x40000;
        let mut page_ref = rt::room!(JitPageReference);
        if total_size >= split_threshold {
            Self::split_jit_page(&raw mut page_ref, start, total_size);
        } else {
            Self::lookup_jit_page(&raw mut page_ref, start, total_size);
        }
        let _page_ref = rt::guard(&raw mut page_ref);
        for size in rt::values(
            VectorElementOfImplCorpusTypeAllocator::begin_const(sizes).__i,
            VectorElementOfImplCorpusTypeAllocator::end_const(sizes).__i,
        ) {
            JitPageReference::register_allocation(&raw mut page_ref, start, size, type_);
            start = start.wrapping_add(size);
        }
    }

    #[cfg(feature = "v8")]
    pub unsafe fn register_jit_allocation_for_testing(obj: usize, size: usize, type_: JitAllocationType) {
        {
            rt::temp!(t, WritableJitAllocation);
            Self::register_jit_allocation(t.p(), obj, size, type_, false);
            t.live();
        }
    }

    #[cfg(feature = "v8")]
    pub unsafe fn unregister_jit_allocation_for_testing(addr: usize, size: usize) {
        {
            rt::temp!(t, JitPageReference);
            Self::lookup_jit_page(t.p(), addr, size);
            JitPageReference::unregister_allocation(t.live(), addr);
        }
    }

    #[cfg(feature = "v8")]
    pub unsafe fn unregister_wasm_allocation(addr: usize, size: usize) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"UnregisterWasmAllocation".as_ptr()));
        {
            rt::temp!(t, JitPageReference);
            Self::lookup_jit_page(t.p(), addr, size);
            JitPageReference::unregister_allocation(t.live(), addr);
        }
    }

    #[cfg(feature = "v8")]
    pub unsafe fn split_jit_page(ret: *mut JitPageReference, addr: usize, size: usize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*TRUSTED_DATA.p()).jit_pages_mutex));
        Self::split_jit_page_locked(ret, addr, size);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn split_jit_page_locked(ret: *mut JitPageReference, mut addr: usize, mut size: usize) {
        rt::object!(JitPageReference, jit_page = Self::lookup_jit_page_locked(addr, size));
        // Split the JitPage into upto three pages.
        let head_size = addr.wrapping_sub(JitPageReference::address(jit_page));
        let mut tail_size = JitPageReference::size(jit_page).wrapping_sub(size).wrapping_sub(head_size);
        if tail_size > 0 {
            let mut tail = std::ptr::null_mut::<JitPage>();
            Self::construct_new_jit_page(&raw mut tail, &raw mut tail_size);
            JitPageReference::shrink(jit_page, tail);
            MapJitPage::emplace_2::<*mut JitPage, usize, *mut *mut JitPage, ThreadIsolationStlAllocator<TreeNodeJitPage>>(
                (*TRUSTED_DATA.p()).jit_pages,
                &mut addr.wrapping_add(size),
                &raw mut tail,
            );
        }
        if head_size > 0 {
            let mut mid = std::ptr::null_mut::<JitPage>();
            Self::construct_new_jit_page(&raw mut mid, &raw mut size);
            JitPageReference::shrink(jit_page, mid);
            // Defense in depth: the cut should not be in the middle of a code object.
            check!(
                JitPageReference::end_of_last_allocation(jit_page) <= JitPageReference::end(jit_page),
                c"jit_page.EndOfLastAllocation() <= jit_page.End()"
            );
            MapJitPage::emplace_2::<
                *mut JitPage,
                *mut usize,
                *mut *mut JitPage,
                ThreadIsolationStlAllocator<TreeNodeJitPage>,
            >((*TRUSTED_DATA.p()).jit_pages, &raw mut addr, &raw mut mid);
            JitPageReference::construct(ret, mid, addr);
            return;
        }
        *ret = JitPageReference::new_move(jit_page);
    }

    #[cfg(feature = "v8")]
    pub unsafe fn split_jit_pages(
        ret: *mut pair<JitPageReference, JitPageReference>,
        addr1: usize,
        size1: usize,
        addr2: usize,
        size2: usize,
    ) {
        if addr1 > addr2 {
            rt::object!(pair<JitPageReference, JitPageReference>, reversed_pair = Self::split_jit_pages(addr2, size2, addr1, size1));
            *ret = pair::<JitPageReference, JitPageReference>::with_u1_move_3::<*mut JitPageReference>(
                &raw mut (*reversed_pair).second,
                &raw mut (*reversed_pair).first,
            );
            return;
        }
        // Make sure there's no overlap. split_jit_page_locked will do additional checks
        // that the sizes don't overflow.
        check_le!(addr1.wrapping_add(size1), addr2, c"addr1 + size1 <= addr2");
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*TRUSTED_DATA.p()).jit_pages_mutex));
        *ret = {
            rt::temp!(t, JitPageReference);
            rt::temp!(t_2, JitPageReference);
            Self::split_jit_page_locked(t.p(), addr1, size1);
            pair::<JitPageReference, JitPageReference>::with_u1_move_3::<*mut JitPageReference>(t.live(), {
                Self::split_jit_page_locked(t_2.p(), addr2, size2);
                t_2.live()
            })
        };
    }

    #[cfg(feature = "v8")]
    pub unsafe fn start_of_jit_allocation_at(inner_pointer: usize, type_: JitAllocationType) -> optional<usize> {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"StartOfJitAllocationAt".as_ptr()));
        rt::object!(optional_2<JitPageReference, OptionalMoveBaseJitPageReference>, page = Self::try_lookup_jit_page(inner_pointer, 1));
        if !optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::to_bool(page) {
            return optional::<usize>::new_2();
        }
        JitPageReference::start_of_allocation_at(
            optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::arrow_mut_2(page),
            inner_pointer,
            type_,
        )
    }

    /// Write-protect a given range of memory. Address and size need to be page
    /// aligned.
    pub unsafe fn write_protect_memory(addr: usize, size: usize, page_permissions: PageAllocatorPermission) -> bool {
        if !Self::enabled() {
            return true;
        }
        MemoryProtectionKey::set_permissions_and_key(
            AddressRegion::with_address(addr, size),
            PagePermissions::NoAccess,
            Self::pkey(),
        )
    }

    /// Try to lookup the start of a jit allocation from inside a signal handler,
    /// returning std::nullopt if a required lock is already held.
    #[cfg(feature = "v8")]
    pub unsafe fn try_lookup_start_of_jit_allocation_at(
        inner_pointer: usize,
        type_: JitAllocationType,
    ) -> optional<usize> {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"TryLookupStartOfJitAllocationAt".as_ptr()));
        rt::object!(optional_2<JitPageReference, OptionalMoveBaseJitPageReference>, page = Self::try_lookup_jit_page_without_blocking(inner_pointer));
        if !optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::to_bool(page) {
            return optional::<usize>::new_2();
        }
        JitPageReference::start_of_allocation_at(
            optional_2::<JitPageReference, OptionalMoveBaseJitPageReference>::arrow_mut_2(page),
            inner_pointer,
            type_,
        )
    }
}

#[cfg(feature = "v8")]
impl WritableJitAllocation {
    pub unsafe fn for_instruction_stream(ret: *mut Self, istream: Tagged<InstructionStream>) {
        Self::construct(
            ret,
            HeapObject::address(istream.arrow() as *const HeapObject),
            InstructionStream::size(istream.arrow()) as usize,
            JitAllocationType::InstructionStream,
            JitAllocationSource::Lookup,
            false,
        );
    }

    pub unsafe fn update_wasm_code_pointer(this: *mut Self, code_pointer: WasmCodePointer, signature_hash: usize) {
        let mut write_scope = rt::room!(optional_2<RwxMemoryWriteScope, OptionalMoveBaseRwxMemoryWriteScope>);
        Self::write_scope_for_api_enforcement(&raw mut write_scope, this);
        let _write_scope = rt::guard(&raw mut write_scope);
        WasmCodePointerTable::update_entrypoint_unlocked(
            get_process_wide_wasm_code_pointer_table(),
            code_pointer,
            (*this).address,
            signature_hash,
        );
    }
}

impl ThreadIsolation {
    /// A special case of lookup_jit_allocation since in Wasm, we sometimes have to
    /// unlock two allocations (jump tables) together.
    #[cfg(feature = "v8")]
    pub unsafe fn lookup_jump_table_allocations(
        ret: *mut WritableJumpTablePair,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
    ) {
        WritableJumpTablePair::construct(
            ret,
            jump_table_address,
            jump_table_size,
            far_jump_table_address,
            far_jump_table_size,
        );
    }
}

#[cfg(feature = "v8")]
impl WritableJumpTablePair {
    pub unsafe fn destroy(this: *mut Self) {
        OptionalJitPageReference::destroy_jit_page_reference(&raw mut (*this).jump_table_pages);
        RwxMemoryWriteScope::destroy(&raw mut (*this).write_scope);
        WritableJitAllocation::destroy(&raw mut (*this).writable_far_jump_table);
        WritableJitAllocation::destroy(&raw mut (*this).writable_jump_table);
    }

    pub unsafe fn construct_with_for_testing_tag(
        this: *mut Self,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
        p5: ForTestingTag,
    ) {
        WritableJitAllocation::for_non_executable_memory(
            &raw mut (*this).writable_jump_table,
            jump_table_address,
            jump_table_size,
            JitAllocationType::WasmJumpTable,
        );
        WritableJitAllocation::for_non_executable_memory(
            &raw mut (*this).writable_far_jump_table,
            far_jump_table_address,
            far_jump_table_size,
            JitAllocationType::WasmFarJumpTable,
        );
        _ = RwxMemoryWriteScope::new(c"for testing".as_ptr());
        (*this).jump_table_pages = OptionalJitPageReference::new();
    }

    pub unsafe fn for_testing(
        ret: *mut Self,
        jump_table_address: usize,
        jump_table_size: usize,
        far_jump_table_address: usize,
        far_jump_table_size: usize,
    ) {
        Self::construct_with_for_testing_tag(
            ret,
            jump_table_address,
            jump_table_size,
            far_jump_table_address,
            far_jump_table_size,
            ForTestingTag { _empty: 0 },
        );
    }
}
