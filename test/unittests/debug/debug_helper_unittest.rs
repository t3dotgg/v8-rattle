// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/debug/debug-helper-unittest.cc

use std::ptr;
use crate::imports::strncmp;
use crate::include::v8_script;
use crate::include::v8_function_callback::PropertyCallbackInfo;
use crate::include::v8_internal::{SMI_SHIFT_SIZE, SMI_TAG_SIZE, int_to_smi};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_primitive::{
    ExternalStringResource, ExternalStringResourceBase, Name, NewStringType, SharedMemoryUsageRecorder, String, null,
    true_, undefined,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::ios::hex_plain;
use crate::lib::memory::{
    ObjectPropertiesResultPtr, StackFrameResultPtr, UniquePtrDebugHelperTestGetFrameStackTest,
    UniquePtrDebugHelperTestGetObjectPropertiesTest, UniquePtrDebugHelperTestGetObjectPropertiesWithOnlyIsolateTest,
    UniquePtrDebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest, allocator, make_unique,
};
use crate::lib::ostream::print_str;
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, add_str_copy, add_string, add_string_copy, eq, eq_str, string};
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SIZE_1, BIT_FIELD_SIZE_16};
use crate::src::base::logging::{check, check_eq, check_eq_3, check_ge_2, unreachable, v8_fatal};
use crate::src::common::globals::{
    AllocationSpace, AllocationType, SMALL_ORDERED_HASH_SET_MIN_CAPACITY, TAGGED_SIZE, WEAK_HEAP_OBJECT_MASK,
};
use crate::src::execution::isolate;
use crate::src::execution::frames::{JavaScriptFrame, StackFrame, StackFrameIterator};
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::ordered_hash_table::SmallOrderedHashSet;
use crate::src::objects::script::Script;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_str;
use crate::test_::unittests::api::api_test_utils::{LocalContext, compile_run_str, v8_str};
use crate::test_::unittests::copies::src::base::logging::cmp_ge_impl_u16;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::test_utils::{CountersMode, TestWithIsolate, TestWithPlatform, WithIsolateMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::tools::debug_helper::debug_helper::{
    HeapAddresses, MemoryAccessResult, ObjectPropertiesResult, ObjectProperty, PropertyBase, PropertyKind,
    StructProperty, TypeCheckResult, get_object_properties, get_stack_frame,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub static MEMORY_FAIL_START: rt::Global<usize> = rt::Global::new(0);

pub static MEMORY_FAIL_END: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryFailureRegion {
    pub _empty: u8,
}

impl MemoryFailureRegion {
    #[inline]
    pub unsafe fn new(start: usize, end: usize) -> Self {
        let this = Self { _empty: 0 };
        *MEMORY_FAIL_START.p().m() = start;
        *MEMORY_FAIL_END.p().m() = end;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *MEMORY_FAIL_START.p().m() = 0;
        *MEMORY_FAIL_END.p().m() = 0;
    }
}

impl rt::Destroy for MemoryFailureRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryFailureRegion) { MemoryFailureRegion::destroy(&*this) }
}

/// Implement the memory-reading callback. This one just fetches memory from the
/// current process, but a real implementation for a debugging extension would
/// fetch memory from the debuggee process or crash dump.
pub unsafe fn read_memory(address: usize, destination: Ptr<rt::c_void>, byte_count: usize) -> MemoryAccessResult {
    if address >= *MEMORY_FAIL_START.p() && address <= *MEMORY_FAIL_END.p() {
        // Simulate failure to read debuggee memory.
        return MemoryAccessResult::AddressValidButInaccessible;
    }
    rt::memcpy(destination, Ptr::new(address as *mut rt::c_void), byte_count);
    MemoryAccessResult::Ok
}

pub unsafe fn read_memory_plain(p0: usize, p1: *mut rt::c_void, p2: usize) -> i32 {
    read_memory(p0, Ptr::new(p1), p2) as i32
}

pub unsafe fn check_prop_base(property: Ptr<PropertyBase>, expected_type: Ptr<i8>, expected_name: Ptr<i8>) {
    rt::check!(
        !{
            rt::temp!(t, string);
            *t.p().m() = string::with_value(c"v8::internal::TaggedValue".p(), rt::zeroed!(allocator<i8>));
            !(eq_str(t.live(), property.type_) || {
                rt::scoped!(string, t_2 = string::with_value(expected_type, rt::zeroed!(allocator<i8>)));
                eq_str(t_2.p(), property.type_)
            })
        },
        v8_fatal,
        c"property.type == std::string(\"v8::internal::TaggedValue\") || property.type == std::string(expected_type)"
    );
    check!(
        eq_str(
            Ptr::to(&mut rt::scoped(string::with_value(expected_name, rt::zeroed!(allocator<i8>))).0),
            property.name
        ),
        c"property.name == std::string(expected_name)"
    );
}

pub unsafe fn check_prop_property_kind(
    property: Ptr<ObjectProperty>,
    expected_type: Ptr<i8>,
    expected_name: Ptr<i8>,
    expected_kind: PropertyKind,
    expected_num_values: usize,
) {
    check_prop_base(property.cast(), expected_type, expected_name);
    check_eq!(property.num_values, expected_num_values, c"property.num_values == expected_num_values");
    check!(property.kind == expected_kind, c"property.kind == expected_kind");
}

pub unsafe fn check_prop_i32(
    property: Ptr<ObjectProperty>,
    expected_type: Ptr<i8>,
    expected_name: Ptr<i8>,
    expected_value: i32,
) {
    check_prop_property_kind(property, expected_type, expected_name, PropertyKind::Single, 1);
    check!(
        *Ptr::new(property.address as *mut i32) == expected_value,
        c"*reinterpret_cast<TValue*>(property.address) == expected_value"
    );
}

pub unsafe fn check_prop_u32(
    property: Ptr<ObjectProperty>,
    expected_type: Ptr<i8>,
    expected_name: Ptr<i8>,
    expected_value: u32,
) {
    check_prop_property_kind(property, expected_type, expected_name, PropertyKind::Single, 1);
    check!(
        *Ptr::new(property.address as *mut u32) == expected_value,
        c"*reinterpret_cast<TValue*>(property.address) == expected_value"
    );
}

pub unsafe fn check_prop_usize(
    property: Ptr<ObjectProperty>,
    expected_type: Ptr<i8>,
    expected_name: Ptr<i8>,
    expected_value: usize,
) {
    check_prop_property_kind(property, expected_type, expected_name, PropertyKind::Single, 1);
    check!(
        *Ptr::new(property.address as *mut usize) == expected_value,
        c"*reinterpret_cast<TValue*>(property.address) == expected_value"
    );
}

pub unsafe fn starts_with(full_string: Ptr<string>, prefix: Ptr<string>) -> bool {
    rt::object!(string, t = full_string.substr(0, prefix.size()));
    eq(t, prefix)
}

pub unsafe fn contains(full_string: Ptr<string>, substr: Ptr<string>) -> bool {
    full_string.find(substr, 0) != usize::MAX
}

pub unsafe fn check_struct_prop(
    property: Ptr<StructProperty>,
    expected_type: Ptr<i8>,
    expected_name: Ptr<i8>,
    expected_offset: usize,
    expected_num_bits: u8,
    expected_shift_bits: u8,
) {
    check_prop_base(property.cast(), expected_type, expected_name);
    check_eq!(property.offset, expected_offset, c"property.offset == expected_offset");
    check_eq!(property.num_bits, expected_num_bits, c"property.num_bits == expected_num_bits");
    check_eq!(property.shift_bits, expected_shift_bits, c"property.shift_bits == expected_shift_bits");
}

pub unsafe fn find_struct_field(property: Ptr<ObjectProperty>, name: Ptr<i8>) -> Ptr<StructProperty> {
    let mut i: usize = 0;
    while i < property.num_struct_fields {
        if eq_str(
            Ptr::to(&mut rt::scoped(string::with_value(name, rt::zeroed!(allocator<i8>))).0),
            (*property.struct_fields.add(i)).name,
        ) {
            return *property.struct_fields.add(i);
        }
        i += 1;
    }
    unreachable!()
}

pub unsafe fn find_prop(props: Ptr<ObjectPropertiesResult>, name: Ptr<string>) -> Ptr<ObjectProperty> {
    for i in 0..props.num_properties {
        if eq_str(name, (*props.properties.add(i)).name) {
            return *props.properties.add(i);
        }
    }
    if !false {
        {
            rt::temp!(t, string);
            add_str_copy(t.p(), c"property '".p(), name);
            rt::temp!(t_2, string);
            add_string(t_2.p(), t.live(), c"' not found".p());
            v8_fatal(c"Check failed: %s.".p(), rt::va!(t_2.live().c_str()))
        }
    }
    unreachable!()
}

pub unsafe fn read_prop(props: Ptr<ObjectPropertiesResult>, name: Ptr<string>) -> u32 {
    let prop = find_prop(props, Ptr::to(&mut rt::scoped(string::new_copy(name)).0));
    *Ptr::new(prop.address as *mut u32)
}

/// A simple implementation of ExternalStringResource that lets us control the
/// result of is_cacheable().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResource {
    pub base: ExternalStringResource,
    pub cacheable: bool,
}

rt::derives!(StringResource, base: ExternalStringResource);

impl StringResource {
    #[inline]
    pub unsafe fn destroy(&self) { ExternalStringResource::destroy(self); }

    #[inline]
    pub unsafe fn new(cacheable: bool) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), cacheable };
        this.vptr = Ptr::new(rt::table!(STRING_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u16> { Ptr::new((const { &rt::utf16::<6>("abcde") }).as_ptr()) }

    #[inline]
    pub unsafe fn length(&self) -> usize { 5 }

    #[inline]
    pub unsafe fn is_cacheable(&self) -> bool { self.cacheable }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResourceVtable {
    pub destroy: unsafe fn(*mut StringResource),
    pub delete: unsafe fn(*mut StringResource),
    pub is_cacheable: unsafe fn(*const StringResource) -> bool,
    pub unaccount: unsafe fn(*mut StringResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const StringResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const StringResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut StringResource),
    pub lock: unsafe fn(*const StringResource),
    pub unlock: unsafe fn(*const StringResource),
    pub data: unsafe fn(*const StringResource) -> *const u16,
    pub length: unsafe fn(*const StringResource) -> usize,
}

pub static STRING_RESOURCE_VTABLE: rt::Const<(rt::VTable<StringResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringResourceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_cacheable: |p0| unsafe { (*p0).is_cacheable() },
        unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
        estimate_memory_usage: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage() },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
        },
        dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
        lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
        unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
        data: |p0| unsafe { (*p0).data().raw() as *const u16 },
        length: |p0| unsafe { (*p0).length() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestDebugHelper {
    pub _empty: u8,
}

impl TestDebugHelper {
    #[inline]
    pub unsafe fn metadata_table_address() -> usize { MemoryChunk::metadata_table_address().raw() as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTestGetObjectPropertiesTest {
    pub base: TestWithIsolate,
}

rt::derives!(DebugHelperTestGetObjectPropertiesTest, base: TestWithIsolate);

impl DebugHelperTestGetObjectPropertiesTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        // Claim we don't know anything about the heap layout.
        let mut heap_addresses = HeapAddresses {
            map_space_first_page: 0,
            old_space_first_page: 0,
            read_only_space_first_page: 0,
            any_heap_pointer: 0,
            metadata_pointer_table: 0,
            isolate_heap_member_offset: 0,
            isolate: 0,
        };
        let mut v = compile_run_str(c"42".p());
        let mut o = Utils::open_direct_handle_data(v.deref().cast());
        rt::scoped!(
            ObjectPropertiesResultPtr,
            props =
                get_object_properties(o.deref_object().ptr(), Some(read_memory_plain), heap_addresses.p(), Ptr::null())
        );
        check!(
            matches!(props.arrow().type_check_result, TypeCheckResult::Smi),
            c"props->type_check_result == d::TypeCheckResult::kSmi"
        );
        check!(
            eq_str(
                Ptr::to(&mut rt::scoped(string::with_value(c"42 (0x2a)".p(), rt::zeroed!(allocator<i8>))).0),
                props.arrow().brief
            ),
            c"props->brief == std::string(\"42 (0x2a)\")"
        );
        check!(
            eq_str(
                Ptr::to(&mut rt::scoped(string::with_value(c"v8::internal::Smi".p(), rt::zeroed!(allocator<i8>))).0),
                props.arrow().type_
            ),
            c"props->type == std::string(\"v8::internal::Smi\")"
        );
        check_eq_3!(props.arrow().num_properties, 0, c"props->num_properties == 0");
        v = compile_run_str(c"[\"a\", \"bc\"]".p());
        o = Utils::open_direct_handle_data(v.deref().cast());
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                o.deref_object().ptr(),
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        check!(
            matches!(props.arrow().type_check_result, TypeCheckResult::UsedMap),
            c"props->type_check_result == d::TypeCheckResult::kUsedMap"
        );
        check!(
            eq_str(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"v8::internal::JSArray".p(), rt::zeroed!(allocator<i8>))).0
                ),
                props.arrow().type_
            ),
            c"props->type == std::string(\"v8::internal::JSArray\")"
        );
        check_eq_3!(props.arrow().num_properties, 4, c"props->num_properties == 4");
        check_prop_property_kind(
            *props.arrow().properties.add(0),
            c"v8::internal::TaggedMember<v8::internal::Map>".p(),
            c"map".p(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *props.arrow().properties.add(1),
            c"v8::internal::TaggedMember<v8::internal::Object>".p(),
            c"properties_or_hash".p(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *props.arrow().properties.add(2),
            c"v8::internal::TaggedMember<v8::internal::FixedArrayBase>".p(),
            c"elements".p(),
            PropertyKind::Single,
            1,
        );
        check_prop_u32(
            *props.arrow().properties.add(3),
            c"v8::internal::TaggedMember<v8::internal::Object>".p(),
            c"length".p(),
            int_to_smi(2) as u32,
        );
        // We need to supply some valid address for decompression before reading the
        // elements from the JSArray.
        heap_addresses.any_heap_pointer = o.deref_object().ptr();
        let properties_or_hash = *Ptr::new((*props.arrow().properties.add(1)).address as *mut u32);
        let elements = *Ptr::new((*props.arrow().properties.add(2)).address as *mut u32);
        // The properties_or_hash_code field should be an empty fixed array. Since
        // that is at a known offset, we should be able to detect it even without
        // any ability to read memory.
        {
            let _failure = rt::scoped(MemoryFailureRegion::new(0, usize::MAX));
            props.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(get_object_properties(
                    properties_or_hash as usize,
                    Some(read_memory_plain),
                    heap_addresses.p(),
                    Ptr::null(),
                ))
                .0,
            ));
            check!(
                matches!(props.arrow().type_check_result, TypeCheckResult::ObjectPointerValidButInaccessible),
                c"props->type_check_result == d::TypeCheckResult::kObjectPointerValidButInaccessible"
            );
            check!(
                eq_str(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"v8::internal::HeapObject".p(),
                            rt::zeroed!(allocator<i8>)
                        ))
                        .0
                    ),
                    props.arrow().type_
                ),
                c"props->type == std::string(\"v8::internal::HeapObject\")"
            );
            check_eq_3!(props.arrow().num_properties, 1, c"props->num_properties == 1");
            check_prop_property_kind(
                *props.arrow().properties.add(0),
                c"v8::internal::TaggedMember<v8::internal::Map>".p(),
                c"map".p(),
                PropertyKind::Single,
                1,
            );
            // "maybe" prefix indicates that get_object_properties recognized the offset
            // within the page as matching a known object, but didn't know whether the
            // object is on the right page. This response can only happen in builds
            // without pointer compression, because otherwise heap addresses would be at
            // deterministic locations within the heap reservation.
            check!(starts_with(Ptr::to(&mut rt::scoped(string::with_value(props.arrow().brief, rt::zeroed!(allocator<i8>))).0), Ptr::to(&mut rt::scoped(string::with_value(c"EmptyFixedArray".p(), rt::zeroed!(allocator<i8>))).0)), c"COMPRESS_POINTERS_BOOL ? StartsWith(props->brief, \"EmptyFixedArray\") : Contains(props->brief, \"maybe EmptyFixedArray\")");
            // Provide a heap first page so the API can be more sure.
            heap_addresses.read_only_space_first_page = i_isolate.heap_mut().read_only_space().first_page_address();
            props.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(get_object_properties(
                    properties_or_hash as usize,
                    Some(read_memory_plain),
                    heap_addresses.p(),
                    Ptr::null(),
                ))
                .0,
            ));
            check!(
                matches!(props.arrow().type_check_result, TypeCheckResult::ObjectPointerValidButInaccessible),
                c"props->type_check_result == d::TypeCheckResult::kObjectPointerValidButInaccessible"
            );
            check!(
                eq_str(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"v8::internal::HeapObject".p(),
                            rt::zeroed!(allocator<i8>)
                        ))
                        .0
                    ),
                    props.arrow().type_
                ),
                c"props->type == std::string(\"v8::internal::HeapObject\")"
            );
            check_eq_3!(props.arrow().num_properties, 1, c"props->num_properties == 1");
            check_prop_property_kind(
                *props.arrow().properties.add(0),
                c"v8::internal::TaggedMember<v8::internal::Map>".p(),
                c"map".p(),
                PropertyKind::Single,
                1,
            );
            check!(
                starts_with(
                    Ptr::to(&mut rt::scoped(string::with_value(props.arrow().brief, rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"EmptyFixedArray".p(), rt::zeroed!(allocator<i8>))).0)
                ),
                c"StartsWith(props->brief, \"EmptyFixedArray\")"
            );
        }
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                elements as usize,
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        check!(
            matches!(props.arrow().type_check_result, TypeCheckResult::UsedMap),
            c"props->type_check_result == d::TypeCheckResult::kUsedMap"
        );
        check!(
            eq_str(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"v8::internal::FixedArray".p(), rt::zeroed!(allocator<i8>))).0
                ),
                props.arrow().type_
            ),
            c"props->type == std::string(\"v8::internal::FixedArray\")"
        );
        check_eq_3!(props.arrow().num_properties, 3, c"props->num_properties == 3");
        let map_property = *props.arrow().properties.add(0);
        let length_property = *props.arrow().properties.add(1);
        let objects_property = *props.arrow().properties.add(2);
        check_prop_property_kind(
            map_property,
            c"v8::internal::TaggedMember<v8::internal::Map>".p(),
            c"map".p(),
            PropertyKind::Single,
            1,
        );
        check_prop_u32(length_property, c"uint32_t".p(), c"length".p(), 2);
        check_prop_property_kind(
            objects_property,
            c"v8::internal::TaggedMember<v8::internal::Object>".p(),
            c"objects".p(),
            PropertyKind::ArrayOfKnownSize,
            2,
        );
        // Get the second string value from the FixedArray.
        let second_string_address = *Ptr::new(objects_property.address as *mut u32).add(1);
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                second_string_address as usize,
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        check!(
            matches!(props.arrow().type_check_result, TypeCheckResult::UsedMap),
            c"props->type_check_result == d::TypeCheckResult::kUsedMap"
        );
        check!(
            eq_str(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"v8::internal::SeqOneByteString".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                ),
                props.arrow().type_
            ),
            c"props->type == std::string(\"v8::internal::SeqOneByteString\")"
        );
        check_eq_3!(props.arrow().num_properties, 4, c"props->num_properties == 4");
        check_prop_property_kind(
            *props.arrow().properties.add(0),
            c"v8::internal::TaggedMember<v8::internal::Map>".p(),
            c"map".p(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *props.arrow().properties.add(1),
            c"uint32_t".p(),
            c"raw_hash_field".p(),
            PropertyKind::Single,
            1,
        );
        check_prop_i32(*props.arrow().properties.add(2), c"int32_t".p(), c"length".p(), 2);
        check_prop_property_kind(
            *props.arrow().properties.add(3),
            c"char".p(),
            c"chars".p(),
            PropertyKind::ArrayOfKnownSize,
            2,
        );
        check_eq!(
            strncmp(c"bc".as_ptr(), Ptr::new((*props.arrow().properties.add(3)).address as *mut i8).raw(), 2),
            0,
            c"strncmp(\"bc\", reinterpret_cast<const char*>(props->properties[3]->address), 2) == 0"
        );
        // Read the second string again, using a type hint instead of the map. All of
        // its properties should match what we read last time.
        rt::scoped!(ObjectPropertiesResultPtr, props2 = ObjectPropertiesResultPtr::new());
        {
            let mut heap_addresses_without_ro_space = heap_addresses;
            heap_addresses_without_ro_space.read_only_space_first_page = 0;
            let map_ptr = (*props.arrow().properties.add(0)).address;
            let map_map_ptr = *Ptr::new(map_ptr as *mut u32) as usize;
            let map_address: usize = {
                (*rt::scoped(get_object_properties(
                    map_map_ptr,
                    Some(read_memory_plain),
                    heap_addresses_without_ro_space.p(),
                    Ptr::null(),
                ))
                .0
                .arrow()
                .properties
                .add(0))
                .address
            };
            let _failure =
                rt::scoped(MemoryFailureRegion::new(map_address, map_address.wrapping_add(Map::SIZE as usize)));
            props2.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(get_object_properties(
                    second_string_address as usize,
                    Some(read_memory_plain),
                    heap_addresses_without_ro_space.p(),
                    c"v8::internal::String".p(),
                ))
                .0,
            ));
            // The first page of each heap space can be automatically detected when
            // pointer compression is active, so we expect to use known maps instead
            // of the type hint.
            let _cmp = matches!(props2.arrow().type_check_result, TypeCheckResult::KnownMapPointer);
            rt::check!(_cmp, v8_fatal, c"props2->type_check_result == d::TypeCheckResult::kKnownMapPointer");
            check!(
                eq_str(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"v8::internal::SeqOneByteString".p(),
                            rt::zeroed!(allocator<i8>)
                        ))
                        .0
                    ),
                    props2.arrow().type_
                ),
                c"props2->type == std::string(\"v8::internal::SeqOneByteString\")"
            );
            check_eq_3!(props2.arrow().num_properties, 4, c"props2->num_properties == 4");
            check_prop_property_kind(
                *props2.arrow().properties.add(3),
                c"char".p(),
                c"chars".p(),
                PropertyKind::ArrayOfKnownSize,
                2,
            );
            check_eq_3!(props2.arrow().num_guessed_types, 0, c"props2->num_guessed_types == 0");
            check_prop_u32(
                *props2.arrow().properties.add(0),
                c"v8::internal::TaggedMember<v8::internal::Map>".p(),
                c"map".p(),
                *Ptr::new((*props.arrow().properties.add(0)).address as *mut u32),
            );
            check_prop_i32(
                *props2.arrow().properties.add(1),
                c"uint32_t".p(),
                c"raw_hash_field".p(),
                *Ptr::new((*props.arrow().properties.add(1)).address as *mut i32),
            );
            check_prop_i32(*props2.arrow().properties.add(2), c"int32_t".p(), c"length".p(), 2);
        }
        // Try a weak reference.
        props2.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                second_string_address as usize | WEAK_HEAP_OBJECT_MASK,
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        rt::scoped!(string, weak_ref_prefix = string::with_value(c"weak ref to ".p(), rt::zeroed!(allocator<i8>)));
        rt::check!(
            !{
                rt::temp!(t, string);
                add_string_copy(t.p(), weak_ref_prefix.p(), props.arrow().brief);
                !eq_str(t.live(), props2.arrow().brief)
            },
            v8_fatal,
            c"weak_ref_prefix + props->brief == props2->brief"
        );
        check!(
            matches!(props2.arrow().type_check_result, TypeCheckResult::UsedMap),
            c"props2->type_check_result == d::TypeCheckResult::kUsedMap"
        );
        check!(
            eq_str(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"v8::internal::SeqOneByteString".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                ),
                props2.arrow().type_
            ),
            c"props2->type == std::string(\"v8::internal::SeqOneByteString\")"
        );
        check_eq_3!(props2.arrow().num_properties, 4, c"props2->num_properties == 4");
        check_prop_u32(
            *props2.arrow().properties.add(0),
            c"v8::internal::TaggedMember<v8::internal::Map>".p(),
            c"map".p(),
            *Ptr::new((*props.arrow().properties.add(0)).address as *mut u32),
        );
        check_prop_u32(
            *props2.arrow().properties.add(1),
            c"uint32_t".p(),
            c"raw_hash_field".p(),
            *Ptr::new((*props.arrow().properties.add(1)).address as *mut u32),
        );
        check_prop_i32(*props2.arrow().properties.add(2), c"int32_t".p(), c"length".p(), 2);
        // Build a complicated string (multi-level cons with slices inside) to test
        // string printing.
        v = compile_run_str(c"\n    const alphabet = \"abcdefghijklmnopqrstuvwxyz\";\n    alphabet.substr(3,20) + alphabet.toUpperCase().substr(5,15) + \"7\"".p());
        o = Utils::open_direct_handle_data(v.deref().cast());
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                o.deref_object().ptr(),
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        check!(
            contains(
                Ptr::to(&mut rt::scoped(string::with_value(props.arrow().brief, rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"\"defghijklmnopqrstuvwFGHIJKLMNOPQRST7\"".p(),
                        rt::zeroed!(allocator<i8>)
                    ))
                    .0
                )
            ),
            c"Contains(props->brief, \"\\\"defghijklmnopqrstuvwFGHIJKLMNOPQRST7\\\"\")"
        );
        // Cause a failure when reading the "second" pointer within the top-level
        // ConsString.
        {
            check_prop_property_kind(
                *props.arrow().properties.add(4),
                c"v8::internal::TaggedMember<v8::internal::String>".p(),
                c"second".p(),
                PropertyKind::Single,
                1,
            );
            let second_address = (*props.arrow().properties.add(4)).address;
            let _failure = rt::scoped(MemoryFailureRegion::new(second_address, second_address.wrapping_add(4)));
            props.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(get_object_properties(
                    o.deref_object().ptr(),
                    Some(read_memory_plain),
                    heap_addresses.p(),
                    Ptr::null(),
                ))
                .0,
            ));
            check!(
                contains(
                    Ptr::to(&mut rt::scoped(string::with_value(props.arrow().brief, rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"\"defghijklmnopqrstuvwFGHIJKLMNOPQRST...\"".p(),
                            rt::zeroed!(allocator<i8>)
                        ))
                        .0
                    )
                ),
                c"Contains(props->brief, \"\\\"defghijklmnopqrstuvwFGHIJKLMNOPQRST...\\\"\")"
            );
        }
        // Build a very long string.
        v = compile_run_str(c"'a'.repeat(1000)".p());
        o = Utils::open_direct_handle_data(v.deref().cast());
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                o.deref_object().ptr(),
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        rt::check!(
            !{
                rt::temp!(t, string);
                *t.p().m() = string::with_value(props.arrow().brief, rt::zeroed!(allocator<i8>));
                let a_2 = t.live();
                rt::temp!(t_4, string);
                *t_4.p().m() = string::with_n(80, b'a' as i8, rt::zeroed!(allocator<i8>));
                rt::temp!(t_3, string);
                add_str(t_3.p(), c"\"".p(), t_4.live());
                rt::temp!(t_2, string);
                add_string(t_2.p(), t_3.live(), c"...\"".p());
                !contains(a_2, t_2.live())
            },
            v8_fatal,
            c"Contains(props->brief, \"\\\"\" + std::string(80, 'a') + \"...\\\"\")"
        );
        // get_object_properties can read cacheable external strings.
        heap_addresses.metadata_pointer_table = TestDebugHelper::metadata_table_address();
        let string_resource = rt::new_at(
            rt::operator_new(size_of::<StringResource>()).cast::<StringResource>(),
            StringResource::new(true),
        );
        let cachable_external_string = String::new_external_two_byte(isolate, string_resource.cast());
        o = DirectHandle::<Object, Handle<Object>>::from_direct_handle(Utils::open_direct_handle_string(
            cachable_external_string.to_local_checked().deref(),
        ));
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                o.deref_object().ptr(),
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        check!(
            contains(
                Ptr::to(&mut rt::scoped(string::with_value(props.arrow().brief, rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"\"abcde\"".p(), rt::zeroed!(allocator<i8>))).0)
            ),
            c"Contains(props->brief, \"\\\"abcde\\\"\")"
        );
        check_prop_property_kind(
            *props.arrow().properties.add(5),
            c"char16_t".p(),
            c"raw_characters".p(),
            PropertyKind::ArrayOfKnownSize,
            string_resource.length(),
        );
        check_eq!(
            (*props.arrow().properties.add(5)).address,
            string_resource.data().raw() as usize,
            c"props->properties[5]->address == reinterpret_cast<uintptr_t>(string_resource->data())"
        );
        // get_object_properties cannot read uncacheable external strings.
        let external_string = String::new_external_two_byte(
            isolate,
            rt::new_at(
                rt::operator_new(size_of::<StringResource>()).cast::<StringResource>(),
                StringResource::new(false),
            )
            .cast(),
        );
        o = DirectHandle::<Object, Handle<Object>>::from_direct_handle(Utils::open_direct_handle_string(
            external_string.to_local_checked().deref(),
        ));
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                o.deref_object().ptr(),
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        let _cmp =
            rt::scoped(string::with_value(props.arrow().brief, rt::zeroed!(allocator<i8>))).0.find_str(c"\"".p(), 0)
                == usize::MAX;
        rt::check!(_cmp, v8_fatal, c"std::string(props->brief).find(\"\\\"\") == std::string::npos");
        // Build a basic JS object and get its properties.
        v = compile_run_str(c"({a: 1, b: 2})".p());
        o = Utils::open_direct_handle_data(v.deref().cast());
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                o.deref_object().ptr(),
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        // Objects constructed from literals get their properties placed inline, so
        // the get_object_properties response should include an array.
        let prop = find_prop(
            props.deref(),
            Ptr::to(&mut rt::scoped(string::with_value(c"in-object properties".p(), rt::zeroed!(allocator<i8>))).0),
        );
        check_prop_property_kind(
            prop,
            c"v8::internal::TaggedMember<v8::internal::Object>".p(),
            c"in-object properties".p(),
            PropertyKind::ArrayOfKnownSize,
            2,
        );
        // The second item in that array is the SMI value 2 from the object literal.
        props2.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                *Ptr::new(prop.address as *mut u32).add(1) as usize,
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        check!(
            eq_str(
                Ptr::to(&mut rt::scoped(string::with_value(c"2 (0x2)".p(), rt::zeroed!(allocator<i8>))).0),
                props2.arrow().brief
            ),
            c"props2->brief == std::string(\"2 (0x2)\")"
        );
        // Verify the result for a heap object field which is itself a struct: the
        // "entries" field on a DescriptorArray.
        // Start by getting the object's map and the map's descriptor array.
        let map_ptr = read_prop(
            props.deref(),
            Ptr::to(&mut rt::scoped(string::with_value(c"map".p(), rt::zeroed!(allocator<i8>))).0),
        ) as usize;
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(map_ptr, Some(read_memory_plain), heap_addresses.p(), Ptr::null())).0,
        ));
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                read_prop(
                    props.deref(),
                    Ptr::to(
                        &mut rt::scoped(string::with_value(c"instance_descriptors".p(), rt::zeroed!(allocator<i8>))).0,
                    ),
                ) as usize,
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        check_eq_3!(props.arrow().num_properties, 6, c"props->num_properties == false ? 7 : 6");
        // It should have at least two descriptors (possibly plus slack).
        check_prop_property_kind(
            *props.arrow().properties.add(1),
            c"uint16_t".p(),
            c"number_of_all_descriptors".p(),
            PropertyKind::Single,
            1,
        );
        let number_of_all_descriptors = *Ptr::new((*props.arrow().properties.add(1)).address as *mut u16);
        let _cmp = cmp_ge_impl_u16(number_of_all_descriptors, 2);
        rt::check!(_cmp, v8_fatal, c"number_of_all_descriptors >= 2");
        // The "entries" property should describe the struct layout for each
        // element in the array.
        let descriptor_idx: i32 = 5;
        let descriptors = *props.arrow().properties.offset(descriptor_idx as isize);
        // No C++ type is reported directly because there may not be an actual C++
        // struct with this layout, hence the empty string in this check.
        check_prop_property_kind(
            descriptors,
            /* type= */ Ptr::new(rt::EMPTY.as_ptr()),
            c"entries".p(),
            PropertyKind::ArrayOfKnownSize,
            number_of_all_descriptors as usize,
        );
        check_eq_3!(descriptors.size, 3 * TAGGED_SIZE, c"descriptors.size == 3 * i::kTaggedSize");
        check_eq_3!(descriptors.num_struct_fields, 3, c"descriptors.num_struct_fields == 3");
        check_struct_prop(
            *descriptors.struct_fields.add(0),
            c"v8::internal::TaggedMember<v8::internal::PrimitiveHeapObject>".p(),
            c"key".p(),
            (0 * TAGGED_SIZE) as usize,
            0,
            0,
        );
        check_struct_prop(
            *descriptors.struct_fields.add(1),
            c"v8::internal::TaggedMember<v8::internal::Object>".p(),
            c"details".p(),
            (1 * TAGGED_SIZE) as usize,
            0,
            0,
        );
        check_struct_prop(
            *descriptors.struct_fields.add(2),
            c"v8::internal::TaggedMember<v8::internal::Object>".p(),
            c"value".p(),
            (2 * TAGGED_SIZE) as usize,
            0,
            0,
        );
        // Build a basic JS function and get its properties. This will allow us to
        // exercise bitfield functionality.
        v = compile_run_str(c"(function () {})".p());
        o = Utils::open_direct_handle_data(v.deref().cast());
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                o.deref_object().ptr(),
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                read_prop(
                    props.deref(),
                    Ptr::to(
                        &mut rt::scoped(string::with_value(c"shared_function_info".p(), rt::zeroed!(allocator<i8>))).0,
                    ),
                ) as usize,
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        let flags = find_prop(
            props.deref(),
            Ptr::to(&mut rt::scoped(string::with_value(c"flags".p(), rt::zeroed!(allocator<i8>))).0),
        );
        check_ge_2!(flags.num_struct_fields, 3, c"flags.num_struct_fields >= 3");
        check_struct_prop(*flags.struct_fields.add(0), c"FunctionKind".p(), c"function_kind".p(), 0, 5, 0);
        check_struct_prop(*flags.struct_fields.add(1), c"bool".p(), c"is_native".p(), 0, 1, 5);
        check_struct_prop(*flags.struct_fields.add(2), c"bool".p(), c"is_strict".p(), 0, 1, 6);
        // Get data about a different bitfield struct which is contained within a smi.
        v = compile_run_str(c"Promise.resolve(42)".p());
        o = Utils::open_direct_handle_data(v.deref().cast());
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                o.deref_object().ptr(),
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        let promise_flags = find_prop(
            props.deref(),
            Ptr::to(&mut rt::scoped(string::with_value(c"flags".p(), rt::zeroed!(allocator<i8>))).0),
        );
        check_eq_3!(promise_flags.num_struct_fields, 5, c"promise_flags.num_struct_fields == 5");
        check_struct_prop(
            *promise_flags.struct_fields.add(0),
            c"Promise::PromiseState".p(),
            c"status".p(),
            0,
            2,
            (SMI_TAG_SIZE + SMI_SHIFT_SIZE + 0) as u8,
        );
        check_struct_prop(
            *promise_flags.struct_fields.add(1),
            c"bool".p(),
            c"is_native_resolver_invoked".p(),
            0,
            1,
            (SMI_TAG_SIZE + SMI_SHIFT_SIZE + 2) as u8,
        );
        check_struct_prop(
            *promise_flags.struct_fields.add(2),
            c"bool".p(),
            c"has_handler".p(),
            0,
            1,
            (SMI_TAG_SIZE + SMI_SHIFT_SIZE + 3) as u8,
        );
        check_struct_prop(
            *promise_flags.struct_fields.add(3),
            c"bool".p(),
            c"is_silent".p(),
            0,
            1,
            (SMI_TAG_SIZE + SMI_SHIFT_SIZE + 4) as u8,
        );
        check_struct_prop(
            *promise_flags.struct_fields.add(4),
            c"uint32_t".p(),
            c"async_task_id".p(),
            0,
            26,
            (SMI_TAG_SIZE + SMI_SHIFT_SIZE + 5) as u8,
        );
        // Get data about trusted objects with protected fields.
        // TODO(ishell): add debug-helper support for trusted objects, currently
        // it uses the main cage's base to decompresses protected fields.
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugHelperTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetObjectProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-helper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 151)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-helper-unittest.cc".p(), 151), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-helper-unittest.cc".p(), 151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugHelperTestGetObjectPropertiesTest>(TestFactoryImpl::<DebugHelperTestGetObjectPropertiesTest>::new_debug_helper_test_get_object_properties_test())).0).release().cast())
    };
}

impl DebugHelperTestGetObjectPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_HELPER_TEST_GET_OBJECT_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTestGetObjectPropertiesTestVtable {
    pub destroy: unsafe fn(*mut DebugHelperTestGetObjectPropertiesTest),
    pub delete: unsafe fn(*mut DebugHelperTestGetObjectPropertiesTest),
    pub set_up: unsafe fn(*mut DebugHelperTestGetObjectPropertiesTest),
    pub tear_down: unsafe fn(*mut DebugHelperTestGetObjectPropertiesTest),
    pub test_body: unsafe fn(*mut DebugHelperTestGetObjectPropertiesTest),
    pub setup: unsafe fn(*mut DebugHelperTestGetObjectPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_HELPER_TEST_GET_OBJECT_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugHelperTestGetObjectPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugHelperTestGetObjectPropertiesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest {
    pub base: TestWithIsolate,
}

rt::derives!(DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest, base: TestWithIsolate);

impl DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let i_isolate = isolate.cast::<isolate::Isolate>();
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let heap = i_isolate.heap_mut();
        // The debug helper uses the undefined value (which is supposed to be in
        // read-only space) and the empty script (which is in old space)
        // as reference objects to locate the first pages of the spaces.
        // If the heap setup moves these reference objects, update the debug
        // helper.
        let undefined_value = cast::<HeapObject, Object, _, TaggedHeapObject>(
            Utils::open_direct_handle_primitive(undefined(isolate).deref()).deref_object(),
        );
        // No public API hands out a startup object that lives in old space.
        let empty_script = heap.empty_script().base;
        check!(
            (*heap.read_only_space().pages().front()).contains(undefined_value.address()),
            c"heap->read_only_space()->pages().front()->Contains( undefined_value.address())"
        );
        check!(
            heap.old_space().first_page_mut().contains(empty_script.address()),
            c"heap->old_space()->first_page()->Contains(empty_script.address())"
        );
        // Check inspections of objects with only the isolate pointer work correctly.
        let heap_addresses = HeapAddresses {
            map_space_first_page: 0,
            old_space_first_page: 0,
            read_only_space_first_page: 0,
            any_heap_pointer: 0,
            metadata_pointer_table: 0,
            isolate_heap_member_offset: 0,
            isolate: i_isolate.raw() as usize,
        };
        let true_value = cast::<HeapObject, Object, _, TaggedHeapObject>(
            Utils::open_direct_handle_primitive(true_(isolate).deref().cast()).deref_object(),
        );
        let null_value = cast::<HeapObject, Object, _, TaggedHeapObject>(
            Utils::open_direct_handle_primitive(null(isolate).deref()).deref_object(),
        );
        rt::scoped!(
            ObjectPropertiesResultPtr,
            props =
                get_object_properties(true_value.base.ptr(), Some(read_memory_plain), heap_addresses.p(), Ptr::null())
        );
        check!(
            starts_with(
                Ptr::to(&mut rt::scoped(string::with_value(props.arrow().brief, rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"TrueValue".p(), rt::zeroed!(allocator<i8>))).0)
            ),
            c"StartsWith(props->brief, \"TrueValue\")"
        );
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                null_value.base.ptr(),
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        check!(
            starts_with(
                Ptr::to(&mut rt::scoped(string::with_value(props.arrow().brief, rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"NullValue".p(), rt::zeroed!(allocator<i8>))).0)
            ),
            c"StartsWith(props->brief, \"NullValue\")"
        );
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                empty_script.base.ptr(),
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        check!(
            starts_with(
                Ptr::to(&mut rt::scoped(string::with_value(props.arrow().brief, rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"EmptyScript".p(), rt::zeroed!(allocator<i8>))).0)
            ),
            c"StartsWith(props->brief, \"EmptyScript\")"
        );
        // A new string should live in neither read-only space nor old space, except
        // in single-generation builds.
        let string = Utils::open_direct_handle_string(
            String::new_from_utf8_literal_with_type::<12, 12>(
                isolate,
                Ptr::new(rt::literal(b"test string\0")),
                NewStringType::Normal,
            )
            .deref(),
        )
        .deref();
        check!(!heap.in_space(string.base, AllocationSpace::RO_SPACE), c"!heap->InSpace(string, RO_SPACE)");
        check!(
            FlagValues::SINGLE_GENERATION.to_value() || !heap.in_space(string.base, AllocationSpace::OLD_SPACE),
            c"v8_flags.single_generation || !heap->InSpace(string, OLD_SPACE)"
        );
        props.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(get_object_properties(
                string.base.base.ptr(),
                Some(read_memory_plain),
                heap_addresses.p(),
                Ptr::null(),
            ))
            .0,
        ));
        rt::object!(expected = stringstream::construct());
        print_str(
            print_str(expected.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"test string\" (0x".p())
                .shl_2(Some(hex_plain))
                .shl_usize(string.base.base.ptr()),
            c" <v8::internal::SeqOneByteString>)".p(),
        );
        rt::check!(
            !{
                rt::temp!(t, string);
                expected.str(t.p());
                !eq_str(t.live(), props.arrow().brief)
            },
            v8_fatal,
            c"expected.str() == props->brief"
        );
    }
}

pub static DEBUG_HELPER_TEST_GET_OBJECT_PROPERTIES_WITH_ONLY_ISOLATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_helper_test_get_object_properties_with_only_isolate_test_test_info() {
    *DEBUG_HELPER_TEST_GET_OBJECT_PROPERTIES_WITH_ONLY_ISOLATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugHelperTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetObjectPropertiesWithOnlyIsolate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-helper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 503)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-helper-unittest.cc".p(), 503), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-helper-unittest.cc".p(), 503), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugHelperTestGetObjectPropertiesWithOnlyIsolateTest>(TestFactoryImpl::<DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest>::new_debug_helper_test_get_object_properties_with_only_isolate_test())).0).release().cast())
    };
}

impl DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_HELPER_TEST_GET_OBJECT_PROPERTIES_WITH_ONLY_ISOLATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTestGetObjectPropertiesWithOnlyIsolateTestVtable {
    pub destroy: unsafe fn(*mut DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest),
    pub delete: unsafe fn(*mut DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest),
    pub set_up: unsafe fn(*mut DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest),
    pub tear_down: unsafe fn(*mut DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest),
    pub test_body: unsafe fn(*mut DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest),
    pub setup:
        unsafe fn(*mut DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_HELPER_TEST_GET_OBJECT_PROPERTIES_WITH_ONLY_ISOLATE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugHelperTestGetObjectPropertiesWithOnlyIsolateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugHelperTestGetObjectPropertiesWithOnlyIsolateTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn frame_iteration_check(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    rt::local!(iter = StackFrameIterator::construct(info.get_isolate().cast()));
    let mut i: i32 = 0;
    while !iter.done() {
        {
            let frame = iter.frame();
            check!(i != 0 || frame.type_() == StackFrame::EXIT, c"i != 0 || (frame->type() == i::StackFrame::EXIT)");
            rt::scoped!(StackFrameResultPtr, props = get_stack_frame(frame.fp(), Some(read_memory_plain)));
            if frame.is_javascript() {
                let js_frame = JavaScriptFrame::cast(frame);
                check_eq_3!(props.arrow().num_properties, 9, c"props->num_properties == 9");
                let js_function = js_frame.function();
                // This one is Tagged, not TaggedMember, because it's from the stack.
                check_prop_usize(
                    *props.arrow().properties.add(0),
                    c"v8::internal::Tagged<v8::internal::JSFunction>".p(),
                    c"currently_executing_jsfunction".p(),
                    js_function.base.base.ptr(),
                );
                let shared_function_info = js_function.shared();
                let script = cast::<Script, HeapObject, _, Tagged<Script>>(shared_function_info.script());
                check_prop_u32(
                    *props.arrow().properties.add(1),
                    c"v8::internal::TaggedMember<v8::internal::Object>".p(),
                    c"script_name".p(),
                    script.name().ptr() as u32,
                );
                check_prop_u32(
                    *props.arrow().properties.add(2),
                    c"v8::internal::TaggedMember<v8::internal::Object>".p(),
                    c"script_source".p(),
                    script.source().base.base.ptr() as u32,
                );
                let scope_info = shared_function_info.scope_info();
                check_prop_u32(
                    *props.arrow().properties.add(3),
                    c"v8::internal::TaggedMember<v8::internal::Object>".p(),
                    c"function_name".p(),
                    scope_info.function_name().ptr() as u32,
                );
                check_prop_property_kind(
                    *props.arrow().properties.add(6),
                    Ptr::new(rt::EMPTY.as_ptr()),
                    c"function_character_offset".p(),
                    PropertyKind::Single,
                    1,
                );
                let function_character_offset = *props.arrow().properties.add(6);
                check_eq_3!(
                    function_character_offset.num_struct_fields,
                    2,
                    c"function_character_offset.num_struct_fields == 2"
                );
                check_struct_prop(
                    *function_character_offset.struct_fields.add(0),
                    c"v8::internal::TaggedMember<v8::internal::Object>".p(),
                    c"start".p(),
                    0,
                    0,
                    0,
                );
                check_struct_prop(
                    *function_character_offset.struct_fields.add(1),
                    c"v8::internal::TaggedMember<v8::internal::Object>".p(),
                    c"end".p(),
                    4,
                    0,
                    0,
                );
                let context_local_count = scope_info.context_local_count();
                let local_names = *props.arrow().properties.add(4);
                check_prop_property_kind(
                    local_names,
                    c"v8::internal::TaggedMember<v8::internal::String>".p(),
                    c"context_local_names".p(),
                    PropertyKind::ArrayOfKnownSize,
                    context_local_count as usize,
                );
                for local in 0..context_local_count {
                    check_eq!(*Ptr::new(local_names.address as *mut u32).offset(local as isize), scope_info.context_inlined_local_name(local).base.base.ptr() as u32, c"reinterpret_cast<i::Tagged_t*>(local_names.address)[local] == static_cast<i::Tagged_t>( scope_info->ContextInlinedLocalName(local).ptr())");
                }
                let local_infos = *props.arrow().properties.add(5);
                check_prop_property_kind(
                    local_infos,
                    c"v8::internal::TaggedMember<v8::internal::Object>".p(),
                    c"context_local_infos".p(),
                    PropertyKind::ArrayOfKnownSize,
                    context_local_count as usize,
                );
                check_eq!(
                    local_infos.address,
                    local_names.address.wrapping_add(context_local_count.wrapping_mul(TAGGED_SIZE) as usize),
                    c"local_infos.address == local_names.address + context_local_count * i::kTaggedSize"
                );
                // The shifts of these fields include the Smi tag.
                let smi_shift = SMI_TAG_SIZE + SMI_SHIFT_SIZE;
                check_struct_prop(
                    find_struct_field(local_infos, c"is_parameter".p()),
                    c"bool".p(),
                    c"is_parameter".p(),
                    0,
                    BIT_FIELD_SIZE_1 as u8,
                    smi_shift.wrapping_add(BIT_FIELD_SHIFT_6) as u8,
                );
                check_struct_prop(
                    find_struct_field(local_infos, c"parameter_number_or_position".p()),
                    c"uint32_t".p(),
                    c"parameter_number_or_position".p(),
                    0,
                    BIT_FIELD_SIZE_16 as u8,
                    smi_shift.wrapping_add(BIT_FIELD_SHIFT_7) as u8,
                );
                // These are Tagged too because they are stack slots.
                check_prop_usize(
                    *props.arrow().properties.add(7),
                    c"v8::internal::Tagged<v8::internal::Object>".p(),
                    c"receiver".p(),
                    js_frame.receiver().ptr(),
                );
                let arguments = *props.arrow().properties.add(8);
                let argc = js_frame.get_actual_argument_count();
                check_prop_property_kind(
                    arguments,
                    c"v8::internal::Tagged<v8::internal::Object>".p(),
                    c"arguments".p(),
                    PropertyKind::ArrayOfKnownSize,
                    argc as usize,
                );
                for arg in 0..argc {
                    check_eq!(
                        *Ptr::new(arguments.address as *mut usize).offset(arg as isize),
                        js_frame.get_parameter(arg as i32).ptr(),
                        c"reinterpret_cast<Address*>(arguments.address)[arg] == js_frame->GetParameter(arg).ptr()"
                    );
                }
            } else {
                check_eq_3!(props.arrow().num_properties, 0, c"props->num_properties == 0");
            }
            iter.advance();
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn frame_iteration_check_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    frame_iteration_check(rt::same_bytes(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTestGetFrameStackTest {
    pub base: TestWithIsolate,
}

rt::derives!(DebugHelperTestGetFrameStackTest, base: TestWithIsolate);

impl DebugHelperTestGetFrameStackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let obj = ObjectTemplate::make(isolate, Local::new());
        obj.set_native_data_property(
            Local::from_local(v8_str(c"xxx".p())),
            Some(frame_iteration_check_plain),
            None,
            Local::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        check!(Ptr::to(&mut env.arrow().global().set(env.local(), Local::from_local(v8_str(c"obj".p())), Local::from_local_object(Ptr::to(&mut obj.new_instance(env.local())).to_local_checked()))).from_just_move(), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
        // Cover matched, under-applied, and over-applied argument counts.
        Ptr::to(&mut Ptr::to(&mut v8_script::Script::compile(env.local(), v8_str(c"function exact(a) {  return obj.xxx;}function underapplied(a, b, c) {  return exact(40);}function overapplied(x) {  return underapplied(41);}overapplied(42, 43);".p()), Ptr::null())).to_local_checked().run(env.local())).to_local_checked();
    }
}

pub static DEBUG_HELPER_TEST_GET_FRAME_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_debug_helper_test_get_frame_stack_test_test_info() {
    *DEBUG_HELPER_TEST_GET_FRAME_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DebugHelperTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetFrameStack".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/debug/debug-helper-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    642,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-helper-unittest.cc".p(),
                642,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-helper-unittest.cc".p(),
                642,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDebugHelperTestGetFrameStackTest>(
                    TestFactoryImpl::<DebugHelperTestGetFrameStackTest>::new_debug_helper_test_get_frame_stack_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DebugHelperTestGetFrameStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DEBUG_HELPER_TEST_GET_FRAME_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTestGetFrameStackTestVtable {
    pub destroy: unsafe fn(*mut DebugHelperTestGetFrameStackTest),
    pub delete: unsafe fn(*mut DebugHelperTestGetFrameStackTest),
    pub set_up: unsafe fn(*mut DebugHelperTestGetFrameStackTest),
    pub tear_down: unsafe fn(*mut DebugHelperTestGetFrameStackTest),
    pub test_body: unsafe fn(*mut DebugHelperTestGetFrameStackTest),
    pub setup: unsafe fn(*mut DebugHelperTestGetFrameStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_HELPER_TEST_GET_FRAME_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugHelperTestGetFrameStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugHelperTestGetFrameStackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest {
    pub base: TestWithIsolate,
}

rt::derives!(DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest, base: TestWithIsolate);

impl DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest {
    pub unsafe fn test_body(&self) {
        rt::object!(context = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = context.i_isolate();
        let factory = isolate.factory();
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        let set = <DirectHandle<SmallOrderedHashSet>>::from_handle(
            factory.new_small_ordered_hash_set(SMALL_ORDERED_HASH_SET_MIN_CAPACITY, AllocationType::Young),
        );
        let number_of_buckets: usize = 2;
        check_eq_3!(number_of_buckets, set.number_of_buckets(), c"number_of_buckets == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        // Verify with the definition of SmallOrderedHashSet in
        // src\objects\ordered-hash-table.tq.
        let heap_addresses = HeapAddresses {
            map_space_first_page: 0,
            old_space_first_page: 0,
            read_only_space_first_page: 0,
            any_heap_pointer: 0,
            metadata_pointer_table: 0,
            isolate_heap_member_offset: 0,
            isolate: 0,
        };
        rt::scoped!(
            ObjectPropertiesResultPtr,
            props = get_object_properties(set.ptr(), Some(read_memory_plain), heap_addresses.p(), Ptr::null())
        );
        let _cmp = matches!(props.arrow().type_check_result, TypeCheckResult::UsedMap);
        rt::check!(_cmp, v8_fatal, c"props->type_check_result == d::TypeCheckResult::kUsedMap");
        let _cmp = cmp_eq_impl_str(
            props.arrow().type_,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"v8::internal::SmallOrderedHashSet".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"props->type == std::string(\"v8::internal::SmallOrderedHashSet\")");
        // The variable-length tail (data, hash and chain tables) is not visible to
        // Torque and thus not reported by the debug helper.
        check_eq_3!(props.arrow().num_properties, 5, c"props->num_properties == 5");
        check_prop_property_kind(
            *props.arrow().properties.add(0),
            c"v8::internal::TaggedMember<v8::internal::Map>".p(),
            c"map".p(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *props.arrow().properties.add(1),
            c"uint8_t".p(),
            c"number_of_elements".p(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *props.arrow().properties.add(2),
            c"uint8_t".p(),
            c"number_of_deleted_elements".p(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *props.arrow().properties.add(3),
            c"uint8_t".p(),
            c"number_of_buckets".p(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *props.arrow().properties.add(4),
            c"uint8_t".p(),
            c"padding".p(),
            PropertyKind::ArrayOfKnownSize,
            1,
        );
    }
}

pub static DEBUG_HELPER_TEST_SMALL_ORDERED_HASH_SET_GET_OBJECT_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_helper_test_small_ordered_hash_set_get_object_properties_test_test_info() {
    *DEBUG_HELPER_TEST_SMALL_ORDERED_HASH_SET_GET_OBJECT_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugHelperTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedHashSetGetObjectProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-helper-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 670)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-helper-unittest.cc".p(), 670), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-helper-unittest.cc".p(), 670), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest>(TestFactoryImpl::<DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest>::new_debug_helper_test_small_ordered_hash_set_get_object_properties_test())).0).release().cast())
    };
}

impl DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_HELPER_TEST_SMALL_ORDERED_HASH_SET_GET_OBJECT_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTestVtable {
    pub destroy: unsafe fn(*mut DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest),
    pub delete: unsafe fn(*mut DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest),
    pub set_up: unsafe fn(*mut DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest),
    pub tear_down: unsafe fn(*mut DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest),
    pub test_body: unsafe fn(*mut DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest),
    pub setup:
        unsafe fn(*mut DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_HELPER_TEST_SMALL_ORDERED_HASH_SET_GET_OBJECT_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
