// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/intl-objects.cc, src/objects/intl-objects.h
// What libv8.so has in another form than src/objects/intl_objects.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;

pub unsafe fn available_collations(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(get_keyword_values(c"collation".as_ptr(), &raw mut status)));
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
    }
    {
        rt::temp!(t, function_5<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>>);
        rt::temp!(t_2, function_3<*const i8>);
        function_5::<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>>::construct(
            t.p(),
            AvailableCollationsClosure { _empty: 0 },
        );
        Intl::to_js_array(
            isolate,
            t.live(),
            enumeration.get(),
            {
                <function_3<*const i8>>::construct(t_2.p(), Some(Intl::remove_collation));
                t_2.live()
            },
            true,
        )
    }
}

pub unsafe fn available_numbering_systems(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(get_available_names(&raw mut status)));
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
    }
    // Need to filter out isAlgorithmic
    {
        rt::temp!(t, function_5<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>>);
        rt::temp!(t_2, function_3<*const i8>);
        function_5::<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>>::construct(
            t.p(),
            AvailableNumberingSystemsClosure { _empty: 0 },
        );
        Intl::to_js_array(
            isolate,
            t.live(),
            enumeration.get(),
            {
                <function_3<*const i8>>::construct_2(t_2.p(), AvailableNumberingSystemsClosure_2 { _empty: 0 });
                t_2.live()
            },
            true,
        )
    }
}

pub unsafe fn available_time_zones(isolate: *mut Isolate) -> MaybeDirectHandle<JSArray> {
    let mut status = U_ZERO_ERROR;
    rt::scoped!(unique_ptr<StringEnumeration, default_delete<StringEnumeration>>, enumeration = unique_ptr::<StringEnumeration, default_delete<StringEnumeration>>::with_ptr(create_time_zone_id_enumeration(UCAL_ZONE_TYPE_CANONICAL_LOCATION, ptr::null(), ptr::null(), &raw mut status)));
    if u_failure(status) != 0 {
        throw_new_error!(isolate, new_range_error(MessageTemplate::IcuError));
    }
    Intl::to_js_array(
        isolate,
        &mut rt::scoped(
            function_5::<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>>::from_mutrtcvoid(
                ptr::null_mut(),
            ),
        )
        .0,
        enumeration.get(),
        &mut rt::scoped(<function_3<*const i8>>::from_mutrtcvoid(ptr::null_mut())).0,
        true,
    )
}

impl Intl {
    pub unsafe fn to_js_array(
        isolate: *mut Isolate,
        transforms: *const function_5<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>>,
        enumeration: *mut StringEnumeration,
        removes: *const function_3<*const i8>,
        sort: bool,
    ) -> MaybeDirectHandle<JSArray> {
        let mut status = U_ZERO_ERROR;
        rt::scoped!(vector<string, allocator<string>>, array = vector::<string, allocator<string>>::new());
        let mut item: *const i8 = ((**(enumeration as *const *const StringEnumerationVtable)).next)(
            enumeration,
            ptr::null_mut(),
            &raw mut status,
        );
        while u_success(status) != 0 && !item.is_null() {
            {
                rt::scoped!(string, current = string::with_value(item, rt::zeroed!(allocator<i8>)));
                if !functional::eq(transforms, ptr::null_mut()) {
                    {
                        rt::temp!(t, string);
                        function_5::<__policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)>>::call_str(t.p(), transforms, item);
                        string::assign_move(&raw mut current, t.live());
                    }
                }
                if functional::eq(removes, ptr::null_mut())
                    || !function_3::call(removes, string::c_str_i8(&raw const current))
                {
                    vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                        &raw mut array,
                        &raw const current,
                    );
                }
            }
            item = ((**(enumeration as *const *const StringEnumerationVtable)).next)(
                enumeration,
                ptr::null_mut(),
                &raw mut status,
            );
        }
        if sort {
            algorithm::sort::<_, *mut string, _, __unwrap_iter_impl<__wrap_iter<*mut string>>>(
                vector::begin_mut(&raw mut array),
                vector::end_mut(&raw mut array),
            );
        }
        vector_to_js_array(isolate, &raw const array)
    }
}
