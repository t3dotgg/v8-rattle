// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-list-format-inl.h, src/objects/js-list-format.cc, src/objects/js-list-format.h
// What libv8.so has in another form than src/objects/js_list_format.rs, or alone.

use super::*;
use crate::lib::functional::{__policy_func, __policy_func_81, __policy_func_82, __policy_storage};

pub unsafe fn format_list_common<T: Copy>(
    isolate: *mut Isolate,
    format: DirectHandle<JSListFormat>,
    list: DirectHandle<FixedArray>,
    format_to_result: *const function_4<
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, *const FormattedValue) -> MaybeDirectHandle<T>>,
    >,
) -> MaybeDirectHandle<T> {
    rt::object!(
        Maybe<vector<UnicodeString, allocator<UnicodeString>>>,
        maybe_array = to_unicode_string_array(isolate, list)
    );
    if Maybe::is_empty_2(maybe_array) {
        return MaybeDirectHandle::from_direct_handle(DirectHandle::<T>::new());
    }
    let mut array = rt::room!(vector<UnicodeString, allocator<UnicodeString>>);
    Maybe::<vector<UnicodeString, allocator<UnicodeString>>>::from_just_unicode_string_vector(
        &raw mut array,
        maybe_array,
    );
    let _array = rt::guard(&raw mut array);
    rt::scoped!(
        ManagedPtr<ListFormatter>,
        formatter = Managed::ptr::<{ ICU_LIST_FORMATTER_TAG }>(
            JSListFormat::icu_formatter(format.arrow().arrow().arrow()).arrow()
        )
    );
    let mut status = U_ZERO_ERROR;
    rt::object!(
        FormattedList,
        formatted = format_strings_to_value(
            ManagedPtr::arrow(&raw mut formatter),
            vector::data_mut(&raw mut array),
            vector::size(&raw const array) as i32,
            &raw mut status
        )
    );
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_type_error(MessageTemplate::IcuError));
    }
    function_4::call_2(format_to_result, isolate, formatted as *const FormattedValue)
}

impl JSListFormat {
    /// https://tc39.es/ecma402/#sec-formatlist
    pub unsafe fn format_list(
        isolate: *mut Isolate,
        format: DirectHandle<Self>,
        list: DirectHandle<FixedArray>,
    ) -> MaybeDirectHandle<String> {
        rt::temp!(t, function_4<__policy_func_82>);
        function_4::<__policy_func_82>::construct_2::<
            Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>,
        >(t.p(), Some(Intl::formatted_to_string));
        format_list_common(isolate, format, list, t.live())
    }

    /// ecma42 https://tc39.es/ecma262/#sec-formatlisttoparts
    pub unsafe fn format_list_to_parts(
        isolate: *mut Isolate,
        format: DirectHandle<Self>,
        list: DirectHandle<FixedArray>,
    ) -> MaybeDirectHandle<JSArray> {
        rt::temp!(t, function_4<__policy_func_81>);
        function_4::<__policy_func_81>::construct_2::<
            Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
        >(t.p(), Some(formatted_list_to_js_array));
        format_list_common(isolate, format, list, t.live())
    }
}
