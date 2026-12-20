// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__hash_table

use crate::imports::{__libcpp_verbose_abort, __next_prime};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::memory;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{
    HashNodeBaseWorker, HashNodeCounter, HashNodeF64, HashNodeStringBasicStringModule, HashTableCounter,
    HashTableEmplaceUniqueClosureModuleGlobal, HashTableWorker, __bucket_list_deallocator, __constrain_hash_2,
    __hash_const_iterator, __hash_iterator, __hash_node, __hash_node_base, __hash_node_destructor, __is_hash_power2_2,
    __next_hash_pow2_2, eq, ne_hash_const_iterator,
};
use crate::lib::math::ceil_2;
use crate::lib::memory::{
    HashSharedPtr, UniquePtrArray, UniquePtrArrayModuleGlobal, UniquePtrArrayStringHashValueType_14, __destroy_at,
    allocator, allocator_traits, shared_ptr, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::tuple::{tuple_0, tuple_1_2};
use crate::lib::unordered_map::UnorderedMapEqualModuleGlobal;
use crate::lib::utility::{
    __try_key_extraction_closure_pair, pair, piecewise_construct_t, swap_mut, swap_mut_5, swap_mut_6,
};
use crate::opaque::__hash_value_type;
use crate::src::d8::copies::lib::memory::{__construct_at_i32, __construct_at_usize};
use crate::src::d8::copies::lib::unordered_map::UnorderedMapHasherModuleGlobal;
use crate::src::d8::d8::{ModuleGlobalHash, Worker};

impl HashNodeF64 {
    #[inline]
    pub unsafe fn construct_f64(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_string_allocator_hash_value_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl HashNodeStringBasicStringModule {
    #[inline]
    pub unsafe fn construct_i8(
        this: *mut Self,
        __hash: usize,
        __na: allocator<Self>,
        __args: *mut pair<Global<Module>, string>,
    ) {
        *(this as *mut __hash_node_base<*mut Self>) =
            __hash_node_base::<*mut Self>::with_next(std::ptr::null_mut::<__hash_node_base<*mut Self>>());
        (*this).__hash = __hash;
        allocator_traits::<allocator<Self>>::construct_pair_allocator_2::<Global<Module>, string>(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableStringBasicStringModule {
    /// --- Member data begin ---
    pub __bucket_list: UniquePtrArrayModuleGlobal,
    pub __first_node: __hash_node_base<*mut HashNodeStringBasicStringModule>,
    pub __size: usize,
    pub __hasher: UnorderedMapHasherModuleGlobal,
    pub __max_load_factor: f32,
}

impl HashTableStringBasicStringModule {
    // --- Member data end ---

    #[inline]
    pub unsafe fn size(this: *mut Self) -> *mut usize { &raw mut (*this).__size }

    #[inline]
    pub unsafe fn hash_function(this: *mut Self) -> *mut UnorderedMapHasherModuleGlobal { &raw mut (*this).__hasher }

    #[inline]
    pub unsafe fn max_load_factor(this: *mut Self) -> *mut f32 { &raw mut (*this).__max_load_factor }

    #[inline]
    pub unsafe fn key_eq(this: *mut Self) -> *mut UnorderedMapEqualModuleGlobal {
        &raw mut (*this).__bucket_list as *mut UnorderedMapEqualModuleGlobal
    }

    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator<HashNodeStringBasicStringModule> {
        &raw mut (*this).__bucket_list as *mut allocator<HashNodeStringBasicStringModule>
    }

    #[inline]
    pub unsafe fn __emplace_unique(
        this: *mut Self,
        __args: *mut pair<Global<Module>, string>,
    ) -> pair<__hash_iterator<*mut HashNodeStringBasicStringModule>, bool> {
        __try_key_extraction_closure_pair::<Global<Module>, string, UnorderedMapHasherModuleGlobal, equal_to<Global<Module>>, ModuleGlobalHash, allocator<pair<Global<Module>, string>>, string, Self, *mut pair<Global<Module>, string>>(HashTableEmplaceUniqueClosureModuleGlobal { this_: this, _of: std::marker::PhantomData }, move |__args2: *mut pair<Global<Module>, string>| -> pair<__hash_iterator<*mut HashNodeStringBasicStringModule>, bool> {
            rt::scoped!(unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>>, h = Self::__construct_node(this, __args2));
            let r = Self::__node_insert_unique(this, <unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>>>::get(&raw const h));
            if r.second {
                <unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>>>::release(&raw mut h);
            }
            r
        }, __args)
    }

    #[inline]
    pub unsafe fn __rehash_unique(this: *mut Self, __n: usize) { Self::__rehash(this, __n); }

    #[inline]
    pub unsafe fn bucket_count(this: *const Self) -> usize {
        __bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut HashNodeStringBasicStringModule>>>::size(
            UniquePtrArrayModuleGlobal::get_deleter(&raw const (*this).__bucket_list),
        )
    }

    #[inline]
    pub unsafe fn __deallocate_node(this: *mut Self, __nd: *mut HashNodeStringBasicStringModule) {
        let alloc_ = Self::__node_alloc(this);
        allocator_traits::<allocator<HashNodeStringBasicStringModule>>::destroy_pair::<Global<Module>, string>(
            *alloc_,
            HashNodeStringBasicStringModule::__get_value(__nd),
        );
        __destroy_at::<HashNodeStringBasicStringModule, (), (), 0>(__nd);
        allocator_traits::<allocator<HashNodeStringBasicStringModule>>::deallocate::<HashNodeStringBasicStringModule>(
            alloc_, __nd, 1,
        );
    }

    #[inline]
    pub unsafe fn __deallocate_node_list(
        this: *mut Self,
        mut __np: *mut __hash_node_base<*mut HashNodeStringBasicStringModule>,
    ) {
        while !__np.is_null() {
            let next = (*__np).__next;
            Self::__deallocate_node(this, __hash_node_base::<*mut HashNodeStringBasicStringModule>::__upcast(__np));
            __np = next;
        }
    }

    #[inline]
    pub unsafe fn new(
        __hf: *const UnorderedMapHasherModuleGlobal,
        __eql: *const UnorderedMapEqualModuleGlobal,
    ) -> Self {
        Self {
            __bucket_list:
                UniquePtrArrayModuleGlobal::with_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                    &mut __bucket_list_deallocator::<
                        allocator<*mut __hash_node_base<*mut HashNodeStringBasicStringModule>>,
                    >::new(),
                ),
            __first_node: __hash_node_base::<*mut HashNodeStringBasicStringModule>::new(),
            __size: 0,
            __hasher: *__hf,
            __max_load_factor: 1.0,
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::__deallocate_node_list(this, (*this).__first_node.__next);
        UniquePtrArrayModuleGlobal::destroy_2(&raw mut (*this).__bucket_list);
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_iterator<*mut HashNodeStringBasicStringModule> {
        __hash_iterator::<*mut HashNodeStringBasicStringModule>::with_node(std::ptr::null_mut::<
            __hash_node_base<*mut HashNodeStringBasicStringModule>,
        >())
    }

    /// Prepare the container for an insertion of the value __value with the hash
    /// __hash. This does a lookup into the container to see if __value is already
    /// present, and performs a rehash if necessary. Returns a pointer to the
    /// existing element if it exists, otherwise nullptr.
    ///
    /// Note that this function does forward exceptions if key_eq() throws, and never
    /// mutates __value or actually inserts into the map.
    pub unsafe fn __node_insert_unique_prepare(
        this: *mut Self,
        __hash: usize,
        __value: *mut pair<Global<Module>, string>,
    ) -> *mut __hash_node_base<*mut HashNodeStringBasicStringModule> {
        let bc = Self::bucket_count(this);
        if bc != 0 {
            let chash = __constrain_hash_2(__hash, bc);
            let mut ndptr = *UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, chash);
            if !ndptr.is_null() {
                ndptr = (*ndptr).__next;
                while !ndptr.is_null()
                    && (__hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(ndptr) == __hash
                        || __constrain_hash_2(
                            __hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(ndptr),
                            bc,
                        ) == chash)
                {
                    if __hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(ndptr) == __hash
                        && (*Self::key_eq(this)).call(
                            HashNodeStringBasicStringModule::__get_value(__hash_node_base::<
                                *mut HashNodeStringBasicStringModule,
                            >::__upcast(ndptr)),
                            __value,
                        )
                    {
                        return ndptr;
                    }
                    ndptr = (*ndptr).__next;
                }
            }
        }
        if (*Self::size(this)).wrapping_add(1) as f32 > bc as f32 * *Self::max_load_factor(this) || bc == 0 {
            Self::__rehash_unique(
                this,
                2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(ceil_2(
                    (*Self::size(this)).wrapping_add(1) as f32 / *Self::max_load_factor(this),
                ))),
            );
        }
        std::ptr::null_mut::<__hash_node_base<*mut HashNodeStringBasicStringModule>>()
    }

    /// Insert the node __nd into the container by pushing it into the right bucket,
    /// and updating size(). Assumes that __nd->__hash is up-to-date, and that
    /// rehashing has already occurred and that no element with the same key exists
    /// in the map.
    pub unsafe fn __node_insert_unique_perform(this: *mut Self, __nd: *mut HashNodeStringBasicStringModule) {
        let bc = Self::bucket_count(this);
        let chash = __constrain_hash_2(
            __hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeStringBasicStringModule>,
            ),
            bc,
        );
        // insert_after __bucket_list_[__chash], or __first_node if bucket is null
        let mut pn = *UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, chash);
        if pn.is_null() {
            pn = __hash_node_base::<*mut HashNodeStringBasicStringModule>::__ptr(&raw mut (*this).__first_node);
            (*(__nd as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>)).__next = (*pn).__next;
            (*pn).__next = __hash_node_base::<*mut HashNodeStringBasicStringModule>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>,
            );
            // fix up __bucket_list_
            *UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, chash) = pn;
            if !(*(__nd as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>)).__next.is_null() {
                *UniquePtrArrayModuleGlobal::index(
                    &raw const (*this).__bucket_list,
                    __constrain_hash_2(
                        __hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(
                            (*(__nd as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>)).__next,
                        ),
                        bc,
                    ),
                ) = __hash_node_base::<*mut HashNodeStringBasicStringModule>::__ptr(
                    __nd as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>,
                );
            }
        } else {
            (*(__nd as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>)).__next = (*pn).__next;
            (*pn).__next = __hash_node_base::<*mut HashNodeStringBasicStringModule>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>,
            );
        }
        let p = Self::size(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn __node_insert_unique(
        this: *mut Self,
        __nd: *mut HashNodeStringBasicStringModule,
    ) -> pair<__hash_iterator<*mut HashNodeStringBasicStringModule>, bool> {
        (*__nd).__hash = (*Self::hash_function(this)).call(HashNodeStringBasicStringModule::__get_value(__nd));
        let mut existing_node = Self::__node_insert_unique_prepare(
            this,
            __hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(
                __nd as *const __hash_node_base<*mut HashNodeStringBasicStringModule>,
            ),
            HashNodeStringBasicStringModule::__get_value(__nd),
        );
        // Insert the node, unless it already exists in the container.
        let mut inserted = false;
        if existing_node.is_null() {
            Self::__node_insert_unique_perform(this, __nd);
            existing_node = __hash_node_base::<*mut HashNodeStringBasicStringModule>::__ptr(
                __nd as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>,
            );
            inserted = true;
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeStringBasicStringModule>::with_node(existing_node), inserted)
    }

    pub unsafe fn __rehash(this: *mut Self, mut __n: usize) {
        if __n == 1 {
            __n = 2;
        } else if (__n & __n.wrapping_sub(1)) != 0 {
            __n = __next_prime(__n);
        }
        let bc = Self::bucket_count(this);
        if __n > bc {
            Self::__do_rehash(this, __n);
        } else if __n < bc {
            __n = __n.max(if __is_hash_power2_2(bc) {
                __next_hash_pow2_2(rt::f32_to_usize(ceil_2(*Self::size(this) as f32 / *Self::max_load_factor(this))))
            } else {
                __next_prime(rt::f32_to_usize(ceil_2(*Self::size(this) as f32 / *Self::max_load_factor(this))))
            });
            if __n < bc {
                Self::__do_rehash(this, __n);
            }
        }
    }

    pub unsafe fn __do_rehash(this: *mut Self, __bucket_count: usize) {
        let ptr_alloc = __bucket_list_deallocator::<
            allocator<*mut __hash_node_base<*mut HashNodeStringBasicStringModule>>,
        >::__alloc_mut(UniquePtrArrayModuleGlobal::get_deleter_mut(
            &raw mut (*this).__bucket_list,
        ));
        UniquePtrArrayModuleGlobal::reset_with_ptr(
            &raw mut (*this).__bucket_list,
            if __bucket_count > 0 {
                allocator_traits::<allocator<*mut __hash_node_base<*mut HashNodeStringBasicStringModule>>>::allocate::<
                    *mut __hash_node_base<*mut HashNodeStringBasicStringModule>,
                >(ptr_alloc, __bucket_count)
            } else {
                std::ptr::null_mut::<*mut __hash_node_base<*mut HashNodeStringBasicStringModule>>()
            },
        );
        *__bucket_list_deallocator::<allocator<*mut __hash_node_base<*mut HashNodeStringBasicStringModule>>>::size_mut(UniquePtrArrayModuleGlobal::get_deleter_mut(&raw mut (*this).__bucket_list)) = __bucket_count;
        if __bucket_count == 0 {
            return;
        }
        for __i in 0..__bucket_count {
            *UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, __i) =
                std::ptr::null_mut::<__hash_node_base<*mut HashNodeStringBasicStringModule>>();
        }
        let mut pp = __hash_node_base::<*mut HashNodeStringBasicStringModule>::__ptr(&raw mut (*this).__first_node);
        let mut cp = (*pp).__next;
        if cp.is_null() {
            return;
        }
        let mut chash =
            __constrain_hash_2(__hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(cp), __bucket_count);
        *UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, chash) = pp;
        let mut phash = chash;
        pp = cp;
        cp = (*cp).__next;
        while !cp.is_null() {
            chash = __constrain_hash_2(
                __hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(cp),
                __bucket_count,
            );
            if chash == phash {
                pp = cp;
            } else if (*UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, chash)).is_null() {
                *UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, chash) = pp;
                pp = cp;
                phash = chash;
            } else {
                let np = cp;
                (*pp).__next = (*np).__next;
                (*np).__next = (**UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, chash)).__next;
                (**UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, chash)).__next = cp;
            }
            cp = (*pp).__next;
        }
    }

    pub unsafe fn find(
        this: *mut Self,
        __k: *const Global<Module>,
    ) -> __hash_iterator<*mut HashNodeStringBasicStringModule> {
        let bc = Self::bucket_count(this);
        if bc != 0 && *Self::size(this) != 0 {
            let hash = (*Self::hash_function(this)).call_module(__k);
            let chash = __constrain_hash_2(hash, bc);
            let mut nd = *UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, chash);
            if !nd.is_null() {
                nd = (*nd).__next;
                while !nd.is_null()
                    && (__hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(nd) == hash
                        || __constrain_hash_2(__hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(nd), bc)
                            == chash)
                {
                    if __hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(nd) == hash
                        && (*Self::key_eq(this)).call_y(
                            HashNodeStringBasicStringModule::__get_value(__hash_node_base::<
                                *mut HashNodeStringBasicStringModule,
                            >::__upcast(nd)),
                            __k,
                        )
                    {
                        return __hash_iterator::with_node(nd);
                    }
                    nd = (*nd).__next;
                }
            }
        }
        Self::end(this)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *mut pair<Global<Module>, string>,
    ) -> unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>>
    {
        let na = Self::__node_alloc(this);
        let mut h = <unique_ptr_2<
            HashNodeStringBasicStringModule,
            __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeStringBasicStringModule>>::allocate::<HashNodeStringBasicStringModule>(
                na, 1,
            ),
            __hash_node_destructor::<allocator<HashNodeStringBasicStringModule>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        // Begin the lifetime of the node itself and the value_type contained within.
        //
        // We don't use the allocator's construct() method to construct the node itself since the
        // Cpp17FooInsertable named requirements don't require the allocator's construct() method
        // to work on anything other than the value_type.
        __construct_at_i32(
            <unique_ptr_2<
                HashNodeStringBasicStringModule,
                __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
            >>::deref(&raw const h),
            /* hash = */ 0,
            *na,
            __args,
        );
        (*<unique_ptr_2<
            HashNodeStringBasicStringModule,
            __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        (*<unique_ptr_2<
            HashNodeStringBasicStringModule,
            __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
        >>::arrow(&raw const h))
        .__hash = (*Self::hash_function(this)).call(HashNodeStringBasicStringModule::__get_value(<unique_ptr_2<
            HashNodeStringBasicStringModule,
            __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
        >>::arrow(
            &raw const h
        )));
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_hash(
        this: *mut Self,
        __hash: usize,
        __args: *mut pair<Global<Module>, string>,
    ) -> unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>>
    {
        let na = Self::__node_alloc(this);
        let mut h = <unique_ptr_2<
            HashNodeStringBasicStringModule,
            __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
        >>::with_p_move(
            allocator_traits::<allocator<HashNodeStringBasicStringModule>>::allocate::<HashNodeStringBasicStringModule>(
                na, 1,
            ),
            __hash_node_destructor::<allocator<HashNodeStringBasicStringModule>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_usize(
            <unique_ptr_2<
                HashNodeStringBasicStringModule,
                __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
            >>::deref(&raw const h),
            /* hash = */ __hash,
            *na,
            __args,
        );
        (*<unique_ptr_2<
            HashNodeStringBasicStringModule,
            __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
        >>::get_deleter(&raw mut h))
        .__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn erase(
        this: *mut Self,
        __p: __hash_const_iterator<*mut HashNodeStringBasicStringModule>,
    ) -> __hash_iterator<*mut HashNodeStringBasicStringModule> {
        let np = __p.__node;
        rt::check!(ne_hash_const_iterator::<__hash_value_type<Global<Module>, string>, pair<Global<Module>, string>>(__p, __hash_const_iterator::<*mut HashNodeStringBasicStringModule>::from___hash_node(Self::end(this))), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:1869: libc++ Hardening assertion __p != end() failed: unordered container::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let mut r = __hash_iterator::<*mut HashNodeStringBasicStringModule>::with_node(np);
        __hash_iterator::<*mut HashNodeStringBasicStringModule>::inc(&raw mut r);
        &mut rt::scoped(Self::remove(this, __p)).0
            as *mut unique_ptr_2<
                HashNodeStringBasicStringModule,
                __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
            >;
        r
    }

    pub unsafe fn __erase_unique(this: *mut Self, __k: *const Global<Module>) -> usize {
        let i = Self::find(this, __k);
        if eq::<__hash_value_type<Global<Module>, string>, pair<Global<Module>, string>>(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __hash_const_iterator::<*mut HashNodeStringBasicStringModule>::from___hash_node(i));
        1
    }

    pub unsafe fn remove(
        this: *mut Self,
        __p: __hash_const_iterator<*mut HashNodeStringBasicStringModule>,
    ) -> unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>>
    {
        // current node
        let cn = __p.__node;
        let bc = Self::bucket_count(this);
        let chash = __constrain_hash_2(__hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(cn), bc);
        // find previous node
        let mut pn = *UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, chash);
        while (*pn).__next != cn {
            pn = (*pn).__next;
        }
        // Fix up __bucket_list_
        // if __pn is not in same bucket (before begin is not in same bucket) &&
        //    if __cn->__next_ is not in same bucket (nullptr is not in same bucket)
        if pn == __hash_node_base::<*mut HashNodeStringBasicStringModule>::__ptr(&raw mut (*this).__first_node)
            || __constrain_hash_2(__hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(pn), bc) != chash
        {
            if (*cn).__next.is_null()
                || __constrain_hash_2(
                    __hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash((*cn).__next),
                    bc,
                ) != chash
            {
                *UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, chash) =
                    std::ptr::null_mut::<__hash_node_base<*mut HashNodeStringBasicStringModule>>();
            }
        }
        // if __cn->__next_ is not in same bucket (nullptr is in same bucket)
        if !(*cn).__next.is_null() {
            let nhash =
                __constrain_hash_2(__hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash((*cn).__next), bc);
            if nhash != chash {
                *UniquePtrArrayModuleGlobal::index(&raw const (*this).__bucket_list, nhash) = pn;
            }
        }
        // remove __cn
        (*pn).__next = (*cn).__next;
        (*cn).__next = std::ptr::null_mut::<__hash_node_base<*mut HashNodeStringBasicStringModule>>();
        let p = Self::size(this);
        *p = (*p).wrapping_sub(1);
        <unique_ptr_2<
            HashNodeStringBasicStringModule,
            __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
        >>::with_p_move(
            __hash_node_base::<*mut HashNodeStringBasicStringModule>::__upcast(cn),
            __hash_node_destructor::<allocator<HashNodeStringBasicStringModule>>::new(Self::__node_alloc(this), true),
        )
    }
}

impl HashTableEmplaceUniqueClosureModuleGlobal {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const Global<Module>,
        __args2: *mut pair<Global<Module>, string>,
    ) -> pair<__hash_iterator<*mut HashNodeStringBasicStringModule>, bool> {
        let hash = (*HashTableStringBasicStringModule::hash_function((*this).this_)).call_module(__key);
        let mut bc = HashTableStringBasicStringModule::bucket_count((*this).this_);
        let mut inserted = false;
        let mut nd = std::ptr::null_mut::<__hash_node_base<*mut HashNodeStringBasicStringModule>>();
        let mut chash: usize = 0;
        '__done: {
            if bc != 0 {
                chash = __constrain_hash_2(hash, bc);
                nd = *UniquePtrArrayModuleGlobal::index(&raw const (*(*this).this_).__bucket_list, chash);
                if !nd.is_null() {
                    nd = (*nd).__next;
                    while !nd.is_null()
                        && (__hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(nd) == hash
                            || __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(nd),
                                bc,
                            ) == chash)
                    {
                        if __hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(nd) == hash
                            && (*HashTableStringBasicStringModule::key_eq((*this).this_)).call_y(
                                HashNodeStringBasicStringModule::__get_value(__hash_node_base::<
                                    *mut HashNodeStringBasicStringModule,
                                >::__upcast(
                                    nd
                                )),
                                __key,
                            )
                        {
                            break '__done;
                        }
                        nd = (*nd).__next;
                    }
                }
            }
            {
                rt::scoped!(unique_ptr_2<HashNodeStringBasicStringModule, __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>>, h = HashTableStringBasicStringModule::__construct_node_hash((*this).this_, hash, __args2));
                if (*HashTableStringBasicStringModule::size((*this).this_)).wrapping_add(1) as f32
                    > bc as f32 * *HashTableStringBasicStringModule::max_load_factor((*this).this_)
                {
                    HashTableStringBasicStringModule::__rehash_unique(
                        (*this).this_,
                        2usize.wrapping_mul(bc).wrapping_add(!__is_hash_power2_2(bc) as usize).max(rt::f32_to_usize(
                            ceil_2(
                                (*HashTableStringBasicStringModule::size((*this).this_)).wrapping_add(1) as f32
                                    / *HashTableStringBasicStringModule::max_load_factor((*this).this_),
                            ),
                        )),
                    );
                    bc = HashTableStringBasicStringModule::bucket_count((*this).this_);
                    chash = __constrain_hash_2(hash, bc);
                }
                // insert_after __bucket_list_[__chash], or __first_node if bucket is null
                let mut pn = *UniquePtrArrayModuleGlobal::index(&raw const (*(*this).this_).__bucket_list, chash);
                if pn.is_null() {
                    pn = __hash_node_base::<*mut HashNodeStringBasicStringModule>::__ptr(
                        &raw mut (*(*this).this_).__first_node,
                    );
                    (*(<unique_ptr_2<
                        HashNodeStringBasicStringModule,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>))
                        .__next = (*pn).__next;
                    (*pn).__next = __hash_node_base::<*mut HashNodeStringBasicStringModule>::__ptr(<unique_ptr_2<
                        HashNodeStringBasicStringModule,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
                    >>::get(
                        &raw const h
                    )
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>);
                    // fix up __bucket_list_
                    *UniquePtrArrayModuleGlobal::index(&raw const (*(*this).this_).__bucket_list, chash) = pn;
                    if !(*(<unique_ptr_2<
                        HashNodeStringBasicStringModule,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>))
                        .__next
                        .is_null()
                    {
                        *UniquePtrArrayModuleGlobal::index(
                            &raw const (*(*this).this_).__bucket_list,
                            __constrain_hash_2(
                                __hash_node_base::<*mut HashNodeStringBasicStringModule>::__hash(
                                    (*(<unique_ptr_2<
                                        HashNodeStringBasicStringModule,
                                        __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
                                    >>::arrow(&raw const h)
                                        as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>))
                                        .__next,
                                ),
                                bc,
                            ),
                        ) = __hash_node_base::<*mut HashNodeStringBasicStringModule>::__ptr(<unique_ptr_2<
                            HashNodeStringBasicStringModule,
                            __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
                        >>::get(
                            &raw const h
                        )
                            as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>);
                    }
                } else {
                    (*(<unique_ptr_2<
                        HashNodeStringBasicStringModule,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
                    >>::arrow(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>))
                        .__next = (*pn).__next;
                    (*pn).__next = <unique_ptr_2<
                        HashNodeStringBasicStringModule,
                        __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
                    >>::get(&raw const h)
                        as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>;
                }
                nd = <unique_ptr_2<
                    HashNodeStringBasicStringModule,
                    __hash_node_destructor<allocator<HashNodeStringBasicStringModule>>,
                >>::release(&raw mut h)
                    as *mut __hash_node_base<*mut HashNodeStringBasicStringModule>;
                // increment size
                let p = HashTableStringBasicStringModule::size((*this).this_);
                *p = (*p).wrapping_add(1);
                inserted = true;
            }
        }
        pair::with_u1(__hash_iterator::<*mut HashNodeStringBasicStringModule>::with_node(nd), inserted)
    }
}

impl HashTableCounter {
    pub unsafe fn clear_string(this: *mut Self) {
        if *Self::size_mut(this) > 0 {
            Self::__deallocate_node_list_hash_value_type(this, (*this).__first_node.__next);
            (*this).__first_node.__next = std::ptr::null_mut::<__hash_node_base<*mut HashNodeCounter>>();
            let bc = Self::bucket_count(this);
            for __i in 0..bc {
                *UniquePtrArrayStringHashValueType_14::index(&raw const (*this).__bucket_list, __i) =
                    std::ptr::null_mut::<__hash_node_base<*mut HashNodeCounter>>();
            }
            *Self::size_mut(this) = 0;
        }
    }
}

impl HashTableWorker {
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        rt::check!(memory::eq::<__hash_node<shared_ptr<Worker>, shared_ptr<Worker>>>(*Self::__node_alloc_mut(this), *Self::__node_alloc_mut(__u)), __libcpp_verbose_abort(c"%s".as_ptr(), c"__hash_table:2089: libc++ Hardening assertion __node_traits::propagate_on_container_swap::value || this->__node_alloc() == __u.__node_alloc() failed: unordered container::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr()));
        let npp = UniquePtrArray::<
            __bucket_list_deallocator<allocator<*mut HashNodeBaseWorker>>,
            *mut HashNodeBaseWorker,
        >::release(&raw mut (*this).__bucket_list);
        UniquePtrArray::<__bucket_list_deallocator<allocator<*mut HashNodeBaseWorker>>, *mut HashNodeBaseWorker>::reset_with_ptr(&raw mut (*this).__bucket_list, UniquePtrArray::<__bucket_list_deallocator<allocator<*mut HashNodeBaseWorker>>, *mut HashNodeBaseWorker>::release(&raw mut (*__u).__bucket_list));
        UniquePtrArray::<__bucket_list_deallocator<allocator<*mut HashNodeBaseWorker>>, *mut HashNodeBaseWorker>::reset_with_ptr(&raw mut (*__u).__bucket_list, npp);
        swap_mut::<usize>(
            __bucket_list_deallocator::<allocator<*mut HashNodeBaseWorker>>::size_mut(UniquePtrArray::<
                __bucket_list_deallocator<allocator<*mut HashNodeBaseWorker>>,
                *mut HashNodeBaseWorker,
            >::get_deleter_mut(
                &raw mut (*this).__bucket_list
            )),
            __bucket_list_deallocator::<allocator<*mut HashNodeBaseWorker>>::size_mut(UniquePtrArray::<
                __bucket_list_deallocator<allocator<*mut HashNodeBaseWorker>>,
                *mut HashNodeBaseWorker,
            >::get_deleter_mut(
                &raw mut (*__u).__bucket_list
            )),
        );
        swap_mut::<*mut HashNodeBaseWorker>(&raw mut (*this).__first_node.__next, &raw mut (*__u).__first_node.__next);
        swap_mut::<usize>(&raw mut (*this).__size, &raw mut (*__u).__size);
        swap_mut_6::<HashSharedPtr<shared_ptr<Worker>>>(
            &raw mut (*this).__bucket_list as *mut HashSharedPtr<shared_ptr<Worker>>,
            &raw mut (*__u).__bucket_list as *mut HashSharedPtr<shared_ptr<Worker>>,
        );
        swap_mut::<f32>(&raw mut (*this).__max_load_factor, &raw mut (*__u).__max_load_factor);
        swap_mut_5::<equal_to<shared_ptr<Worker>>>(
            &raw mut (*this).__bucket_list as *mut equal_to<shared_ptr<Worker>>,
            &raw mut (*__u).__bucket_list as *mut equal_to<shared_ptr<Worker>>,
        );
        if *Self::size_mut(this) > 0 {
            *UniquePtrArray::<__bucket_list_deallocator<allocator<*mut HashNodeBaseWorker>>, *mut HashNodeBaseWorker>::index(&raw const (*this).__bucket_list, __constrain_hash_2(HashNodeBaseWorker::__hash((*this).__first_node.__next), Self::bucket_count(this))) = HashNodeBaseWorker::__ptr(&raw mut (*this).__first_node);
        }
        if *Self::size_mut(__u) > 0 {
            *UniquePtrArray::<__bucket_list_deallocator<allocator<*mut HashNodeBaseWorker>>, *mut HashNodeBaseWorker>::index(&raw const (*__u).__bucket_list, __constrain_hash_2(HashNodeBaseWorker::__hash((*__u).__first_node.__next), Self::bucket_count(__u))) = HashNodeBaseWorker::__ptr(&raw mut (*__u).__first_node);
        }
    }
}
