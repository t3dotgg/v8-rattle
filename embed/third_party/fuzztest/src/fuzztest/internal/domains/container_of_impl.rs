// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.h
// What libv8.so has in another form than third_party/fuzztest/src/fuzztest/internal/domains/container_of_impl.rs, or alone.

use super::*;

/// Common base for container domains. Provides common APIs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerOfImplBase<Derived, T, InnerDomainT, U, V = bool, W = optional<V>> {
    pub base: DomainBase<Derived, T, U, vector<U, allocator<U>>, vector<T, allocator<T>>>,
    pub inner: InnerDomainT,
    /// DO NOT use directly. Use min_size() and max_size() instead.
    pub min_size: usize,
    pub max_size: optional<usize>,
    pub validate_max_size: bool,
    /// Temporary memory dictionary. Collected from tracing the program
    /// execution. It will always be empty if no execution_coverage is found,
    /// for example when running with other fuzzer engines.
    pub temporary_dict: V,
    /// Dictionary provided by the user. It has the same type requirements as
    /// memory dictionaries, but it could be made more general.
    /// TODO(JunyangShao): make it more general.
    pub manual_dict: V,
    pub manual_dict_provider: optional_2<
        function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
        __optional_move_base<
            function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
            __optional_destruct_base<
                function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
            >,
        >,
    >,
    /// Permanent memory dictionary. Contains entries upgraded from
    /// temporary_dict. Upgrade happens when a temporary_dict entry
    /// leads to new coverage.
    pub permanent_dict: V,
    /// Keep tracks of what temporary_dict entry was used in the last dictionary
    /// mutation. Will get upgraded into permanent_dict if it leads to new
    /// coverages.
    pub permanent_dict_candidate: W,
    pub _of: PhantomData<Derived>,
}

impl<Derived: Copy, T: Copy, InnerDomainT: Copy, U: Copy>
    ContainerOfImplBase<Derived, T, InnerDomainT, list<U, allocator<U>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        InnerDomainT: Dtor<(), (), (), 0, 0, 0>,
        __list_imp<U, allocator<U>>: DeleteNode<U>,
    {
        optional_2::<
            function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
            __optional_move_base<
                function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
                __optional_destruct_base<
                    function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
                >,
            >,
        >::destroy(&raw mut (*this).manual_dict_provider);
        <InnerDomainT as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).inner);
        <DomainBase<Derived, T, list<U, allocator<U>>>>::destroy_2(
            this as *mut DomainBase<Derived, T, list<U, allocator<U>>>,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        __policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>: functional::Destroy,
        InnerDomainT: Dtor<(), (), (), 0, 0, 0>,
    {
        optional_2::<
            function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
            __optional_move_base<
                function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
                __optional_destruct_base<
                    function<__policy_func<unsafe fn(*mut vector<T, allocator<T>>, *const __policy_storage)>>,
                >,
            >,
        >::destroy(&raw mut (*this).manual_dict_provider);
        <InnerDomainT as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).inner);
        <DomainBase<Derived, T, list<U, allocator<U>>>>::destroy_3(
            this as *mut DomainBase<Derived, T, list<U, allocator<U>>>,
        );
    }
}
