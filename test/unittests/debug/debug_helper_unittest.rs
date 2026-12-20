// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/debug/debug-helper-unittest.cc

use crate::imports::strncmp;
use crate::include::{v8_object, v8_script};
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_function_callback::PropertyCallbackInfo;
use crate::include::v8_internal::{SMI_SHIFT_SIZE, SMI_TAG_SIZE, int_to_smi};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_primitive::{
    Boolean, ExternalStringResource, ExternalStringResourceBase, Name, NewStringType, Primitive,
    SharedMemoryUsageRecorder, String, null, true_, undefined,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Template};
use crate::include::v8_value::Value;
use crate::lib::ios::hex;
use crate::lib::memory::{
    UniquePtrDebugHelperTestGetFrameStackTest, UniquePtrDebugHelperTestGetObjectPropertiesTest,
    UniquePtrDebugHelperTestGetObjectPropertiesWithOnlyIsolateTest,
    UniquePtrDebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest, allocator, make_unique, unique_ptr,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{add_move_str, add_str, add_str_move, add_str_string, basic_string, eq, eq_str};
use crate::lib::vector::VectorReadOnlyPage;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SIZE_1, BIT_FIELD_SIZE_16};
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, cmp_eq_impl_13, cmp_eq_impl_2, cmp_eq_impl_usize_2, cmp_ge_impl_i32_usize,
    unreachable, v8_fatal,
};
use crate::src::common::globals::{
    AllocationSpace, AllocationType, SMALL_ORDERED_HASH_SET_MIN_CAPACITY, TAGGED_SIZE, WEAK_HEAP_OBJECT_MASK,
};
use crate::src::execution::isolate;
use crate::src::execution::frames::{
    CommonFrameWithJSLinkage, JavaScriptFrame, StackFrame, StackFrameIterator, StackFrameIteratorBase, StackFrameVtable,
};
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::ordered_hash_table::{SmallOrderedHashSet, SmallOrderedHashTableImpl};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_str;
use crate::test_::unittests::api::api_test_utils::{LocalContext, compile_run_str, v8_str};
use crate::test_::unittests::copies::src::base::logging::{cmp_eq_impl_type_check_result, cmp_ge_impl_u16};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::tools::debug_helper::debug_helper::{
    DebugHelperObjectPropertiesResultDeleter, DebugHelperStackFrameResultDeleter, HeapAddresses, MemoryAccessResult,
    ObjectPropertiesResult, ObjectProperty, PropertyBase, PropertyKind, StackFrameResult, StructProperty,
    TypeCheckResult, get_object_properties, get_stack_frame,
};
use rt::offset_of;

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
        *MEMORY_FAIL_START.p() = start;
        *MEMORY_FAIL_END.p() = end;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *MEMORY_FAIL_START.p() = 0;
        *MEMORY_FAIL_END.p() = 0;
    }
}

impl rt::Destroy for MemoryFailureRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryFailureRegion) { MemoryFailureRegion::destroy(this) }
}

/// Implement the memory-reading callback. This one just fetches memory from the
/// current process, but a real implementation for a debugging extension would
/// fetch memory from the debuggee process or crash dump.
pub unsafe fn read_memory(address: usize, destination: *mut rt::c_void, byte_count: usize) -> MemoryAccessResult {
    if address >= *MEMORY_FAIL_START.p() && address <= *MEMORY_FAIL_END.p() {
        // Simulate failure to read debuggee memory.
        return MemoryAccessResult::AddressValidButInaccessible;
    }
    rt::memcpy(destination, address as *mut rt::c_void, byte_count);
    MemoryAccessResult::Ok
}

pub unsafe fn read_memory_plain(p0: usize, p1: *mut rt::c_void, p2: usize) -> i32 { read_memory(p0, p1, p2) as i32 }

pub unsafe fn check_prop_base(property: *const PropertyBase, expected_type: *const i8, expected_name: *const i8) {
    rt::check!(
        !{
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"v8::internal::TaggedValue".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            !(eq_str(t.live(), (*property).type_)
                || eq_str(
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), expected_type, rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    (*property).type_,
                ))
        },
        v8_fatal,
        c"property.type == std::string(\"v8::internal::TaggedValue\") || property.type == std::string(expected_type)"
    );
    rt::check!(
        !{
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), expected_name, rt::zeroed!(allocator<i8>));
            !eq_str(t.live(), (*property).name)
        },
        v8_fatal,
        c"property.name == std::string(expected_name)"
    );
}

pub unsafe fn check_prop_property_kind(
    property: *const ObjectProperty,
    expected_type: *const i8,
    expected_name: *const i8,
    expected_kind: PropertyKind,
    expected_num_values: usize,
) {
    check_prop_base(property as *const PropertyBase, expected_type, expected_name);
    check_eq_3!((*property).num_values, expected_num_values, c"property.num_values == expected_num_values");
    check!((*property).kind == expected_kind, c"property.kind == expected_kind");
}

pub unsafe fn check_prop_i32(
    property: *const ObjectProperty,
    expected_type: *const i8,
    expected_name: *const i8,
    expected_value: i32,
) {
    check_prop_property_kind(property, expected_type, expected_name, PropertyKind::Single, 1);
    check!(
        *((*property).address as *mut i32) == expected_value,
        c"*reinterpret_cast<TValue*>(property.address) == expected_value"
    );
}

pub unsafe fn check_prop_u32(
    property: *const ObjectProperty,
    expected_type: *const i8,
    expected_name: *const i8,
    expected_value: u32,
) {
    check_prop_property_kind(property, expected_type, expected_name, PropertyKind::Single, 1);
    check!(
        *((*property).address as *mut u32) == expected_value,
        c"*reinterpret_cast<TValue*>(property.address) == expected_value"
    );
}

pub unsafe fn check_prop_usize(
    property: *const ObjectProperty,
    expected_type: *const i8,
    expected_name: *const i8,
    expected_value: usize,
) {
    check_prop_property_kind(property, expected_type, expected_name, PropertyKind::Single, 1);
    check!(
        *((*property).address as *mut usize) == expected_value,
        c"*reinterpret_cast<TValue*>(property.address) == expected_value"
    );
}

pub unsafe fn starts_with(full_string: *const basic_string<i8>, prefix: *const basic_string<i8>) -> bool {
    rt::temp!(t, basic_string<i8>);
    <basic_string<i8>>::substr(t.p(), full_string, 0, <basic_string<i8>>::size(prefix));
    eq(t.live(), prefix)
}

pub unsafe fn contains(full_string: *const basic_string<i8>, substr: *const basic_string<i8>) -> bool {
    <basic_string<i8>>::find(full_string, substr, 0) != usize::MAX
}

pub unsafe fn check_struct_prop(
    property: *const StructProperty,
    expected_type: *const i8,
    expected_name: *const i8,
    expected_offset: usize,
    expected_num_bits: u8,
    expected_shift_bits: u8,
) {
    check_prop_base(property as *const PropertyBase, expected_type, expected_name);
    check_eq_3!((*property).offset, expected_offset, c"property.offset == expected_offset");
    let _cmp = cmp_eq_impl_2((*property).num_bits, expected_num_bits);
    rt::check!(_cmp, v8_fatal, c"property.num_bits == expected_num_bits");
    let _cmp = cmp_eq_impl_2((*property).shift_bits, expected_shift_bits);
    rt::check!(_cmp, v8_fatal, c"property.shift_bits == expected_shift_bits");
}

pub unsafe fn find_struct_field(property: *const ObjectProperty, name: *const i8) -> *const StructProperty {
    let mut i: usize = 0;
    while i < (*property).num_struct_fields {
        if {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), name, rt::zeroed!(allocator<i8>));
            eq_str(t.live(), (**(*property).struct_fields.add(i)).base.name)
        } {
            return *(*property).struct_fields.add(i);
        }
        i += 1;
    }
    unreachable!()
}

pub unsafe fn find_prop(props: *const ObjectPropertiesResult, name: *mut basic_string<i8>) -> *const ObjectProperty {
    for i in 0..(*props).num_properties {
        if eq_str(name, (**(*props).properties.add(i)).base.name) {
            return *(*props).properties.add(i);
        }
    }
    if !false {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            v8_fatal(
                c"Check failed: %s.".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"property '".as_ptr(), name);
                            t.live()
                        },
                        c"' not found".as_ptr(),
                    );
                    t_2.live()
                })),
            )
        }
    }
    unreachable!()
}

pub unsafe fn read_prop(props: *const ObjectPropertiesResult, name: *mut basic_string<i8>) -> u32 {
    let prop: *const ObjectProperty = {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_copy(t.p(), name);
        find_prop(props, t.live())
    };
    *((*prop).address as *mut u32)
}

/// A simple implementation of ExternalStringResource that lets us control the
/// result of is_cacheable().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResource {
    pub base: ExternalStringResource,
    pub cacheable: bool,
}

impl StringResource {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExternalStringResource::destroy(this as *mut ExternalStringResource); }

    #[inline]
    pub unsafe fn new(cacheable: bool) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), cacheable };
        this.base.base.vptr = &raw const STRING_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (const { &rt::utf16::<6>("abcde") }).as_ptr() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { 5 }

    #[inline]
    pub unsafe fn is_cacheable(this: *const Self) -> bool { (*this).cacheable }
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
    type_info: std::ptr::null(),
    slots: StringResourceVtable {
        destroy: StringResource::destroy,
        delete: |p0| unsafe {
            StringResource::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_cacheable: StringResource::is_cacheable,
        unaccount: |p0, p1| unsafe { ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1) },
        estimate_memory_usage: |p0| unsafe {
            ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
        },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
        },
        dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
        lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
        unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
        data: StringResource::data,
        length: StringResource::length,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestDebugHelper {
    pub _empty: u8,
}

impl TestDebugHelper {
    #[inline]
    pub unsafe fn metadata_table_address() -> usize { MemoryChunk::metadata_table_address() as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTestGetObjectPropertiesTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DebugHelperTestGetObjectPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let i_isolate = isolate as *mut isolate::Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            context = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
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
        let mut v = compile_run_str(c"42".as_ptr());
        let mut o = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const v) as *const Data);
        rt::scoped!(unique_ptr<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>, props = get_object_properties(o.deref_object().base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>()));
        check!(
            matches!((*props.arrow()).type_check_result, TypeCheckResult::Smi),
            c"props->type_check_result == d::TypeCheckResult::kSmi"
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"42 (0x2a)".as_ptr(), rt::zeroed!(allocator<i8>));
                !eq_str(t.live(), (*props.arrow()).brief)
            },
            v8_fatal,
            c"props->brief == std::string(\"42 (0x2a)\")"
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"v8::internal::Smi".as_ptr(), rt::zeroed!(allocator<i8>));
                !eq_str(t.live(), (*props.arrow()).type_)
            },
            v8_fatal,
            c"props->type == std::string(\"v8::internal::Smi\")"
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>((*props.arrow()).num_properties, 0);
        rt::check!(_cmp, v8_fatal, c"props->num_properties == 0");
        v = compile_run_str(c"[\"a\", \"bc\"]".as_ptr());
        o = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const v) as *const Data);
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(o.deref_object().base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        check!(
            matches!((*props.arrow()).type_check_result, TypeCheckResult::UsedMap),
            c"props->type_check_result == d::TypeCheckResult::kUsedMap"
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"v8::internal::JSArray".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                !eq_str(t.live(), (*props.arrow()).type_)
            },
            v8_fatal,
            c"props->type == std::string(\"v8::internal::JSArray\")"
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>((*props.arrow()).num_properties, 4);
        rt::check!(_cmp, v8_fatal, c"props->num_properties == 4");
        check_prop_property_kind(
            *(*props.arrow()).properties.add(0),
            c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
            c"map".as_ptr(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *(*props.arrow()).properties.add(1),
            c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
            c"properties_or_hash".as_ptr(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *(*props.arrow()).properties.add(2),
            c"v8::internal::TaggedMember<v8::internal::FixedArrayBase>".as_ptr(),
            c"elements".as_ptr(),
            PropertyKind::Single,
            1,
        );
        check_prop_u32(
            *(*props.arrow()).properties.add(3),
            c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
            c"length".as_ptr(),
            int_to_smi(2) as u32,
        );
        // We need to supply some valid address for decompression before reading the
        // elements from the JSArray.
        heap_addresses.any_heap_pointer = o.deref_object().base.ptr();
        let properties_or_hash = *((**(*props.arrow()).properties.add(1)).address as *mut u32);
        let elements = *((**(*props.arrow()).properties.add(2)).address as *mut u32);
        // The properties_or_hash_code field should be an empty fixed array. Since
        // that is at a known offset, we should be able to detect it even without
        // any ability to read memory.
        {
            let _failure = rt::scoped(MemoryFailureRegion::new(0, usize::MAX));
            unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(properties_or_hash as usize, Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
            check!(
                matches!((*props.arrow()).type_check_result, TypeCheckResult::ObjectPointerValidButInaccessible),
                c"props->type_check_result == d::TypeCheckResult::kObjectPointerValidButInaccessible"
            );
            rt::check!(
                !{
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"v8::internal::HeapObject".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    !eq_str(t.live(), (*props.arrow()).type_)
                },
                v8_fatal,
                c"props->type == std::string(\"v8::internal::HeapObject\")"
            );
            let _cmp = cmp_eq_impl_13::<usize, i32>((*props.arrow()).num_properties, 1);
            rt::check!(_cmp, v8_fatal, c"props->num_properties == 1");
            check_prop_property_kind(
                *(*props.arrow()).properties.add(0),
                c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
                c"map".as_ptr(),
                PropertyKind::Single,
                1,
            );
            // "maybe" prefix indicates that get_object_properties recognized the offset
            // within the page as matching a known object, but didn't know whether the
            // object is on the right page. This response can only happen in builds
            // without pointer compression, because otherwise heap addresses would be at
            // deterministic locations within the heap reservation.
            rt::check!(!{
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), (*props.arrow()).brief, rt::zeroed!(allocator<i8>));
                !starts_with(t.live(), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"EmptyFixedArray".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
            }, v8_fatal, c"COMPRESS_POINTERS_BOOL ? StartsWith(props->brief, \"EmptyFixedArray\") : Contains(props->brief, \"maybe EmptyFixedArray\")");
            // Provide a heap first page so the API can be more sure.
            heap_addresses.read_only_space_first_page =
                ReadOnlySpace::first_page_address(Heap::read_only_space(isolate::Isolate::heap(i_isolate)));
            unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(properties_or_hash as usize, Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
            check!(
                matches!((*props.arrow()).type_check_result, TypeCheckResult::ObjectPointerValidButInaccessible),
                c"props->type_check_result == d::TypeCheckResult::kObjectPointerValidButInaccessible"
            );
            rt::check!(
                !{
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"v8::internal::HeapObject".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    !eq_str(t.live(), (*props.arrow()).type_)
                },
                v8_fatal,
                c"props->type == std::string(\"v8::internal::HeapObject\")"
            );
            let _cmp = cmp_eq_impl_13::<usize, i32>((*props.arrow()).num_properties, 1);
            rt::check!(_cmp, v8_fatal, c"props->num_properties == 1");
            check_prop_property_kind(
                *(*props.arrow()).properties.add(0),
                c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
                c"map".as_ptr(),
                PropertyKind::Single,
                1,
            );
            rt::check!(
                !{
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), (*props.arrow()).brief, rt::zeroed!(allocator<i8>));
                    !starts_with(t.live(), {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"EmptyFixedArray".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    })
                },
                v8_fatal,
                c"StartsWith(props->brief, \"EmptyFixedArray\")"
            );
        }
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(elements as usize, Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        check!(
            matches!((*props.arrow()).type_check_result, TypeCheckResult::UsedMap),
            c"props->type_check_result == d::TypeCheckResult::kUsedMap"
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"v8::internal::FixedArray".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                !eq_str(t.live(), (*props.arrow()).type_)
            },
            v8_fatal,
            c"props->type == std::string(\"v8::internal::FixedArray\")"
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>((*props.arrow()).num_properties, 3);
        rt::check!(_cmp, v8_fatal, c"props->num_properties == 3");
        let map_property = *(*props.arrow()).properties.add(0);
        let length_property = *(*props.arrow()).properties.add(1);
        let objects_property = *(*props.arrow()).properties.add(2);
        check_prop_property_kind(
            map_property,
            c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
            c"map".as_ptr(),
            PropertyKind::Single,
            1,
        );
        check_prop_u32(length_property, c"uint32_t".as_ptr(), c"length".as_ptr(), 2);
        check_prop_property_kind(
            objects_property,
            c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
            c"objects".as_ptr(),
            PropertyKind::ArrayOfKnownSize,
            2,
        );
        // Get the second string value from the FixedArray.
        let second_string_address = *((*objects_property).address as *mut u32).add(1);
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(second_string_address as usize, Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        check!(
            matches!((*props.arrow()).type_check_result, TypeCheckResult::UsedMap),
            c"props->type_check_result == d::TypeCheckResult::kUsedMap"
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"v8::internal::SeqOneByteString".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                !eq_str(t.live(), (*props.arrow()).type_)
            },
            v8_fatal,
            c"props->type == std::string(\"v8::internal::SeqOneByteString\")"
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>((*props.arrow()).num_properties, 4);
        rt::check!(_cmp, v8_fatal, c"props->num_properties == 4");
        check_prop_property_kind(
            *(*props.arrow()).properties.add(0),
            c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
            c"map".as_ptr(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *(*props.arrow()).properties.add(1),
            c"uint32_t".as_ptr(),
            c"raw_hash_field".as_ptr(),
            PropertyKind::Single,
            1,
        );
        check_prop_i32(*(*props.arrow()).properties.add(2), c"int32_t".as_ptr(), c"length".as_ptr(), 2);
        check_prop_property_kind(
            *(*props.arrow()).properties.add(3),
            c"char".as_ptr(),
            c"chars".as_ptr(),
            PropertyKind::ArrayOfKnownSize,
            2,
        );
        check_eq!(
            strncmp(c"bc".as_ptr(), (**(*props.arrow()).properties.add(3)).address as *const i8, 2),
            0,
            c"strncmp(\"bc\", reinterpret_cast<const char*>(props->properties[3]->address), 2) == 0"
        );
        // Read the second string again, using a type hint instead of the map. All of
        // its properties should match what we read last time.
        rt::scoped!(unique_ptr<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>, props2 = unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::new());
        {
            let mut heap_addresses_without_ro_space = heap_addresses;
            heap_addresses_without_ro_space.read_only_space_first_page = 0;
            let map_ptr = (**(*props.arrow()).properties.add(0)).address;
            let map_map_ptr = *(map_ptr as *mut u32) as usize;
            let map_address: usize = {
                (**(*rt::scoped(get_object_properties(
                    map_map_ptr,
                    Some(read_memory_plain),
                    &raw const heap_addresses_without_ro_space,
                    std::ptr::null::<i8>(),
                ))
                .0
                .arrow())
                .properties
                .add(0))
                .address
            };
            let _failure =
                rt::scoped(MemoryFailureRegion::new(map_address, map_address.wrapping_add(Map::SIZE as usize)));
            unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props2, &mut rt::scoped(get_object_properties(second_string_address as usize, Some(read_memory_plain), &raw const heap_addresses_without_ro_space, c"v8::internal::String".as_ptr())).0);
            // The first page of each heap space can be automatically detected when
            // pointer compression is active, so we expect to use known maps instead
            // of the type hint.
            let _cmp =
                cmp_eq_impl_type_check_result((*props2.arrow()).type_check_result, TypeCheckResult::KnownMapPointer);
            rt::check!(_cmp, v8_fatal, c"props2->type_check_result == d::TypeCheckResult::kKnownMapPointer");
            rt::check!(
                !{
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"v8::internal::SeqOneByteString".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    !eq_str(t.live(), (*props2.arrow()).type_)
                },
                v8_fatal,
                c"props2->type == std::string(\"v8::internal::SeqOneByteString\")"
            );
            let _cmp = cmp_eq_impl_13::<usize, i32>((*props2.arrow()).num_properties, 4);
            rt::check!(_cmp, v8_fatal, c"props2->num_properties == 4");
            check_prop_property_kind(
                *(*props2.arrow()).properties.add(3),
                c"char".as_ptr(),
                c"chars".as_ptr(),
                PropertyKind::ArrayOfKnownSize,
                2,
            );
            let _cmp = cmp_eq_impl_13::<usize, i32>((*props2.arrow()).num_guessed_types, 0);
            rt::check!(_cmp, v8_fatal, c"props2->num_guessed_types == 0");
            check_prop_u32(
                *(*props2.arrow()).properties.add(0),
                c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
                c"map".as_ptr(),
                *((**(*props.arrow()).properties.add(0)).address as *mut u32),
            );
            check_prop_i32(
                *(*props2.arrow()).properties.add(1),
                c"uint32_t".as_ptr(),
                c"raw_hash_field".as_ptr(),
                *((**(*props.arrow()).properties.add(1)).address as *mut i32),
            );
            check_prop_i32(*(*props2.arrow()).properties.add(2), c"int32_t".as_ptr(), c"length".as_ptr(), 2);
        }
        // Try a weak reference.
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props2, &mut rt::scoped(get_object_properties(second_string_address as usize | WEAK_HEAP_OBJECT_MASK, Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::object!(
            basic_string<i8>,
            weak_ref_prefix =
                <basic_string<i8>>::construct_with_s(c"weak ref to ".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                add_str_string(t.p(), weak_ref_prefix, (*props.arrow()).brief);
                !eq_str(t.live(), (*props2.arrow()).brief)
            },
            v8_fatal,
            c"weak_ref_prefix + props->brief == props2->brief"
        );
        check!(
            matches!((*props2.arrow()).type_check_result, TypeCheckResult::UsedMap),
            c"props2->type_check_result == d::TypeCheckResult::kUsedMap"
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"v8::internal::SeqOneByteString".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                !eq_str(t.live(), (*props2.arrow()).type_)
            },
            v8_fatal,
            c"props2->type == std::string(\"v8::internal::SeqOneByteString\")"
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>((*props2.arrow()).num_properties, 4);
        rt::check!(_cmp, v8_fatal, c"props2->num_properties == 4");
        check_prop_u32(
            *(*props2.arrow()).properties.add(0),
            c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
            c"map".as_ptr(),
            *((**(*props.arrow()).properties.add(0)).address as *mut u32),
        );
        check_prop_u32(
            *(*props2.arrow()).properties.add(1),
            c"uint32_t".as_ptr(),
            c"raw_hash_field".as_ptr(),
            *((**(*props.arrow()).properties.add(1)).address as *mut u32),
        );
        check_prop_i32(*(*props2.arrow()).properties.add(2), c"int32_t".as_ptr(), c"length".as_ptr(), 2);
        // Build a complicated string (multi-level cons with slices inside) to test
        // string printing.
        v = compile_run_str(c"\n    const alphabet = \"abcdefghijklmnopqrstuvwxyz\";\n    alphabet.substr(3,20) + alphabet.toUpperCase().substr(5,15) + \"7\"".as_ptr());
        o = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const v) as *const Data);
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(o.deref_object().base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), (*props.arrow()).brief, rt::zeroed!(allocator<i8>));
                !contains(t.live(), {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"\"defghijklmnopqrstuvwFGHIJKLMNOPQRST7\"".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                })
            },
            v8_fatal,
            c"Contains(props->brief, \"\\\"defghijklmnopqrstuvwFGHIJKLMNOPQRST7\\\"\")"
        );
        // Cause a failure when reading the "second" pointer within the top-level
        // ConsString.
        {
            check_prop_property_kind(
                *(*props.arrow()).properties.add(4),
                c"v8::internal::TaggedMember<v8::internal::String>".as_ptr(),
                c"second".as_ptr(),
                PropertyKind::Single,
                1,
            );
            let second_address = (**(*props.arrow()).properties.add(4)).address;
            let _failure = rt::scoped(MemoryFailureRegion::new(second_address, second_address.wrapping_add(4)));
            unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(o.deref_object().base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
            rt::check!(
                !{
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), (*props.arrow()).brief, rt::zeroed!(allocator<i8>));
                    !contains(t.live(), {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"\"defghijklmnopqrstuvwFGHIJKLMNOPQRST...\"".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    })
                },
                v8_fatal,
                c"Contains(props->brief, \"\\\"defghijklmnopqrstuvwFGHIJKLMNOPQRST...\\\"\")"
            );
        }
        // Build a very long string.
        v = compile_run_str(c"'a'.repeat(1000)".as_ptr());
        o = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const v) as *const Data);
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(o.deref_object().base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), (*props.arrow()).brief, rt::zeroed!(allocator<i8>));
                !contains(t.live(), {
                    add_move_str(
                        t_4.p(),
                        {
                            add_str_move(t_3.p(), c"\"".as_ptr(), {
                                <basic_string<i8>>::construct_with_n(
                                    t_2.p(),
                                    80,
                                    b'a' as i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            });
                            t_3.live()
                        },
                        c"...\"".as_ptr(),
                    );
                    t_4.live()
                })
            },
            v8_fatal,
            c"Contains(props->brief, \"\\\"\" + std::string(80, 'a') + \"...\\\"\")"
        );
        // get_object_properties can read cacheable external strings.
        heap_addresses.metadata_pointer_table = TestDebugHelper::metadata_table_address();
        let string_resource =
            rt::new_at(rt::operator_new(size_of::<StringResource>()) as *mut StringResource, StringResource::new(true));
        let mut cachable_external_string =
            String::new_external_two_byte(isolate, string_resource as *mut ExternalStringResource);
        o = DirectHandle::<Object>::from_direct_handle(Utils::open_direct_handle_string(Local::<String>::deref(
            &MaybeLocal::<String>::to_local_checked(&raw mut cachable_external_string),
        )));
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(o.deref_object().base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), (*props.arrow()).brief, rt::zeroed!(allocator<i8>));
                !contains(t.live(), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"\"abcde\"".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
            },
            v8_fatal,
            c"Contains(props->brief, \"\\\"abcde\\\"\")"
        );
        check_prop_property_kind(
            *(*props.arrow()).properties.add(5),
            c"char16_t".as_ptr(),
            c"raw_characters".as_ptr(),
            PropertyKind::ArrayOfKnownSize,
            StringResource::length(string_resource),
        );
        check_eq_3!(
            (**(*props.arrow()).properties.add(5)).address,
            StringResource::data(string_resource) as usize,
            c"props->properties[5]->address == reinterpret_cast<uintptr_t>(string_resource->data())"
        );
        // get_object_properties cannot read uncacheable external strings.
        let mut external_string = String::new_external_two_byte(
            isolate,
            rt::new_at(rt::operator_new(size_of::<StringResource>()) as *mut StringResource, StringResource::new(false))
                as *mut ExternalStringResource,
        );
        o = DirectHandle::<Object>::from_direct_handle(Utils::open_direct_handle_string(Local::<String>::deref(
            &MaybeLocal::<String>::to_local_checked(&raw mut external_string),
        )));
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(o.deref_object().base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), (*props.arrow()).brief, rt::zeroed!(allocator<i8>));
            cmp_eq_impl_usize_2(<basic_string<i8>>::find_str(t.live(), c"\"".as_ptr(), 0), usize::MAX)
        };
        rt::check!(_cmp, v8_fatal, c"std::string(props->brief).find(\"\\\"\") == std::string::npos");
        // Build a basic JS object and get its properties.
        v = compile_run_str(c"({a: 1, b: 2})".as_ptr());
        o = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const v) as *const Data);
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(o.deref_object().base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        // Objects constructed from literals get their properties placed inline, so
        // the get_object_properties response should include an array.
        let prop: *const ObjectProperty = {
            rt::temp!(t, basic_string<i8>);
            find_prop(props.deref(), {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"in-object properties".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            })
        };
        check_prop_property_kind(
            prop,
            c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
            c"in-object properties".as_ptr(),
            PropertyKind::ArrayOfKnownSize,
            2,
        );
        // The second item in that array is the SMI value 2 from the object literal.
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props2, &mut rt::scoped(get_object_properties(*((*prop).address as *mut u32).add(1) as usize, Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"2 (0x2)".as_ptr(), rt::zeroed!(allocator<i8>));
                !eq_str(t.live(), (*props2.arrow()).brief)
            },
            v8_fatal,
            c"props2->brief == std::string(\"2 (0x2)\")"
        );
        // Verify the result for a heap object field which is itself a struct: the
        // "entries" field on a DescriptorArray.
        // Start by getting the object's map and the map's descriptor array.
        let map_ptr: usize = {
            rt::temp!(t, basic_string<i8>);
            read_prop(props.deref(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"map".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }) as usize
        };
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(map_ptr, Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, unique_ptr<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>);
            *t_2.p() = get_object_properties(
                read_prop(props.deref(), {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"instance_descriptors".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }) as usize,
                Some(read_memory_plain),
                &raw const heap_addresses,
                std::ptr::null::<i8>(),
            );
            unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, t_2.live());
        }
        let _cmp = cmp_eq_impl_13::<usize, i32>((*props.arrow()).num_properties, 6);
        rt::check!(_cmp, v8_fatal, c"props->num_properties == false ? 7 : 6");
        // It should have at least two descriptors (possibly plus slack).
        check_prop_property_kind(
            *(*props.arrow()).properties.add(1),
            c"uint16_t".as_ptr(),
            c"number_of_all_descriptors".as_ptr(),
            PropertyKind::Single,
            1,
        );
        let number_of_all_descriptors = *((**(*props.arrow()).properties.add(1)).address as *mut u16);
        let _cmp = cmp_ge_impl_u16(number_of_all_descriptors, 2);
        rt::check!(_cmp, v8_fatal, c"number_of_all_descriptors >= 2");
        // The "entries" property should describe the struct layout for each
        // element in the array.
        let descriptor_idx: i32 = 5;
        let descriptors = *(*props.arrow()).properties.offset(descriptor_idx as isize) as *const ObjectProperty;
        // No C++ type is reported directly because there may not be an actual C++
        // struct with this layout, hence the empty string in this check.
        check_prop_property_kind(
            descriptors,
            /* type= */ rt::EMPTY.as_ptr(),
            c"entries".as_ptr(),
            PropertyKind::ArrayOfKnownSize,
            number_of_all_descriptors as usize,
        );
        let _cmp = cmp_eq_impl_13::<usize, i32>((*descriptors).size, 3 * TAGGED_SIZE);
        rt::check!(_cmp, v8_fatal, c"descriptors.size == 3 * i::kTaggedSize");
        let _cmp = cmp_eq_impl_13::<usize, i32>((*descriptors).num_struct_fields, 3);
        rt::check!(_cmp, v8_fatal, c"descriptors.num_struct_fields == 3");
        check_struct_prop(
            *(*descriptors).struct_fields.add(0),
            c"v8::internal::TaggedMember<v8::internal::PrimitiveHeapObject>".as_ptr(),
            c"key".as_ptr(),
            (0 * TAGGED_SIZE) as usize,
            0,
            0,
        );
        check_struct_prop(
            *(*descriptors).struct_fields.add(1),
            c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
            c"details".as_ptr(),
            (1 * TAGGED_SIZE) as usize,
            0,
            0,
        );
        check_struct_prop(
            *(*descriptors).struct_fields.add(2),
            c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
            c"value".as_ptr(),
            (2 * TAGGED_SIZE) as usize,
            0,
            0,
        );
        // Build a basic JS function and get its properties. This will allow us to
        // exercise bitfield functionality.
        v = compile_run_str(c"(function () {})".as_ptr());
        o = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const v) as *const Data);
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(o.deref_object().base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, unique_ptr<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>);
            *t_2.p() = get_object_properties(
                read_prop(props.deref(), {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"shared_function_info".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }) as usize,
                Some(read_memory_plain),
                &raw const heap_addresses,
                std::ptr::null::<i8>(),
            );
            unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, t_2.live());
        }
        let flags: *const ObjectProperty = {
            rt::temp!(t, basic_string<i8>);
            find_prop(props.deref(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"flags".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        let _cmp = cmp_ge_impl_i32_usize((*flags).num_struct_fields, 3);
        rt::check!(_cmp, v8_fatal, c"flags.num_struct_fields >= 3");
        check_struct_prop(*(*flags).struct_fields.add(0), c"FunctionKind".as_ptr(), c"function_kind".as_ptr(), 0, 5, 0);
        check_struct_prop(*(*flags).struct_fields.add(1), c"bool".as_ptr(), c"is_native".as_ptr(), 0, 1, 5);
        check_struct_prop(*(*flags).struct_fields.add(2), c"bool".as_ptr(), c"is_strict".as_ptr(), 0, 1, 6);
        // Get data about a different bitfield struct which is contained within a smi.
        v = compile_run_str(c"Promise.resolve(42)".as_ptr());
        o = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const v) as *const Data);
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(o.deref_object().base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        let promise_flags: *const ObjectProperty = {
            rt::temp!(t, basic_string<i8>);
            find_prop(props.deref(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"flags".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            })
        };
        let _cmp = cmp_eq_impl_13::<usize, i32>((*promise_flags).num_struct_fields, 5);
        rt::check!(_cmp, v8_fatal, c"promise_flags.num_struct_fields == 5");
        check_struct_prop(
            *(*promise_flags).struct_fields.add(0),
            c"Promise::PromiseState".as_ptr(),
            c"status".as_ptr(),
            0,
            2,
            (SMI_TAG_SIZE + SMI_SHIFT_SIZE + 0) as u8,
        );
        check_struct_prop(
            *(*promise_flags).struct_fields.add(1),
            c"bool".as_ptr(),
            c"is_native_resolver_invoked".as_ptr(),
            0,
            1,
            (SMI_TAG_SIZE + SMI_SHIFT_SIZE + 2) as u8,
        );
        check_struct_prop(
            *(*promise_flags).struct_fields.add(2),
            c"bool".as_ptr(),
            c"has_handler".as_ptr(),
            0,
            1,
            (SMI_TAG_SIZE + SMI_SHIFT_SIZE + 3) as u8,
        );
        check_struct_prop(
            *(*promise_flags).struct_fields.add(3),
            c"bool".as_ptr(),
            c"is_silent".as_ptr(),
            0,
            1,
            (SMI_TAG_SIZE + SMI_SHIFT_SIZE + 4) as u8,
        );
        check_struct_prop(
            *(*promise_flags).struct_fields.add(4),
            c"uint32_t".as_ptr(),
            c"async_task_id".as_ptr(),
            0,
            26,
            (SMI_TAG_SIZE + SMI_SHIFT_SIZE + 5) as u8,
        );
        // Get data about trusted objects with protected fields.
        // TODO(ishell): add debug-helper support for trusted objects, currently
        // it uses the main cage's base to decompresses protected fields.
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDebugHelperTestGetObjectPropertiesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DebugHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetObjectProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(), 151
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(), 151
            ),
            UniquePtrDebugHelperTestGetObjectPropertiesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DebugHelperTestGetObjectPropertiesTest>>(TestFactoryImplVtable::<DebugHelperTestGetObjectPropertiesTest>::new_debug_helper_test_get_object_properties_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugHelperTestGetObjectPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DEBUG_HELPER_TEST_GET_OBJECT_PROPERTIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: DebugHelperTestGetObjectPropertiesTestVtable {
        destroy: DebugHelperTestGetObjectPropertiesTest::destroy,
        delete: |p0| unsafe {
            DebugHelperTestGetObjectPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugHelperTestGetObjectPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let i_isolate = isolate as *mut isolate::Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            context = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let heap = isolate::Isolate::heap(i_isolate);
        // The debug helper uses the undefined value (which is supposed to be in
        // read-only space) and the empty script (which is in old space)
        // as reference objects to locate the first pages of the spaces.
        // If the heap setup moves these reference objects, update the debug
        // helper.
        let undefined_value = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
            Utils::open_direct_handle_primitive(Local::<Primitive>::deref(&undefined(isolate))).deref_object(),
        );
        // No public API hands out a startup object that lives in old space.
        let empty_script = Heap::empty_script(heap).base;
        check!(
            BasePage::contains(
                *VectorReadOnlyPage::front_const(ReadOnlySpace::pages(Heap::read_only_space(heap))) as *const BasePage,
                undefined_value.address()
            ),
            c"heap->read_only_space()->pages().front()->Contains( undefined_value.address())"
        );
        let object = Heap::old_space(heap) as *mut PagedSpaceBase;
        rt::check!(
            BasePage::contains(PagedSpaceBase::first_page(object) as *const BasePage, empty_script.address()),
            v8_fatal,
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
            isolate: i_isolate as usize,
        };
        let true_value = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
            Utils::open_direct_handle_primitive(Local::<Boolean>::deref(&true_(isolate)) as *const Primitive)
                .deref_object(),
        );
        let null_value = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
            Utils::open_direct_handle_primitive(Local::<Primitive>::deref(&null(isolate))).deref_object(),
        );
        rt::scoped!(unique_ptr<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>, props = get_object_properties(true_value.base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>()));
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), (*props.arrow()).brief, rt::zeroed!(allocator<i8>));
                !starts_with(t.live(), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"TrueValue".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
            },
            v8_fatal,
            c"StartsWith(props->brief, \"TrueValue\")"
        );
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(null_value.base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), (*props.arrow()).brief, rt::zeroed!(allocator<i8>));
                !starts_with(t.live(), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"NullValue".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
            },
            v8_fatal,
            c"StartsWith(props->brief, \"NullValue\")"
        );
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(empty_script.base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), (*props.arrow()).brief, rt::zeroed!(allocator<i8>));
                !starts_with(t.live(), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"EmptyScript".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                })
            },
            v8_fatal,
            c"StartsWith(props->brief, \"EmptyScript\")"
        );
        // A new string should live in neither read-only space nor old space, except
        // in single-generation builds.
        let string = Utils::open_direct_handle_string(Local::<String>::deref(
            &String::new_from_utf8_literal_with_type::<12, 12>(
                isolate,
                rt::literal(b"test string\0"),
                NewStringType::Normal,
            ),
        ))
        .deref();
        check!(!Heap::in_space(heap, string.base, AllocationSpace::RO_SPACE), c"!heap->InSpace(string, RO_SPACE)");
        check!(
            FlagValues::SINGLE_GENERATION.to_bool() || !Heap::in_space(heap, string.base, AllocationSpace::OLD_SPACE),
            c"v8_flags.single_generation || !heap->InSpace(string, OLD_SPACE)"
        );
        unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::assign_move_object_properties_result(&raw mut props, &mut rt::scoped(get_object_properties(string.base.base.ptr(), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::object!(expected = basic_stringstream::construct());
        print_str(
            basic_ostream::shl_usize(
                basic_ostream::shl_2(
                    print_str(
                        (expected as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"\"test string\" (0x".as_ptr(),
                    ),
                    Some(hex),
                ),
                string.base.base.ptr(),
            ),
            c" <v8::internal::SeqOneByteString>)".as_ptr(),
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                basic_stringstream::str(t.p(), expected);
                !eq_str(t.live(), (*props.arrow()).brief)
            },
            v8_fatal,
            c"expected.str() == props->brief"
        );
    }
}

pub static DEBUG_HELPER_TEST_GET_OBJECT_PROPERTIES_WITH_ONLY_ISOLATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_debug_helper_test_get_object_properties_with_only_isolate_test_test_info() {
    *DEBUG_HELPER_TEST_GET_OBJECT_PROPERTIES_WITH_ONLY_ISOLATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDebugHelperTestGetObjectPropertiesWithOnlyIsolateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DebugHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetObjectPropertiesWithOnlyIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    503,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(), 503
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(), 503
            ),
            UniquePtrDebugHelperTestGetObjectPropertiesWithOnlyIsolateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest>>(TestFactoryImplVtable::<DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest>::new_debug_helper_test_get_object_properties_with_only_isolate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DEBUG_HELPER_TEST_GET_OBJECT_PROPERTIES_WITH_ONLY_ISOLATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: DebugHelperTestGetObjectPropertiesWithOnlyIsolateTestVtable {
        destroy: DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest::destroy,
        delete: |p0| unsafe {
            DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugHelperTestGetObjectPropertiesWithOnlyIsolateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn frame_iteration_check(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    rt::local!(
        iter = StackFrameIterator::construct(PropertyCallbackInfo::<Value>::get_isolate(info) as *mut isolate::Isolate)
    );
    let mut i: i32 = 0;
    while !StackFrameIteratorBase::done(iter as *const StackFrameIteratorBase) {
        {
            let frame = StackFrameIterator::frame(iter);
            check!(
                i != 0 || ((**(frame as *const *const StackFrameVtable)).type_)(frame) == StackFrame::EXIT,
                c"i != 0 || (frame->type() == i::StackFrame::EXIT)"
            );
            rt::scoped!(unique_ptr<StackFrameResult, DebugHelperStackFrameResultDeleter>, props = get_stack_frame(StackFrame::fp(frame), Some(read_memory_plain)));
            if StackFrame::is_javascript(frame) {
                let js_frame = JavaScriptFrame::cast(frame);
                let _cmp = cmp_eq_impl_13::<usize, i32>((*props.arrow()).num_properties, 9);
                rt::check!(_cmp, v8_fatal, c"props->num_properties == 9");
                let js_function: Tagged<JSFunction> = JavaScriptFrame::function(js_frame);
                // This one is Tagged, not TaggedMember, because it's from the stack.
                check_prop_usize(
                    *(*props.arrow()).properties.add(0),
                    c"v8::internal::Tagged<v8::internal::JSFunction>".as_ptr(),
                    c"currently_executing_jsfunction".as_ptr(),
                    js_function.base.base.ptr(),
                );
                let shared_function_info = JSFunction::shared(js_function.arrow());
                let script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared_function_info.arrow(),
                ));
                check_prop_u32(
                    *(*props.arrow()).properties.add(1),
                    c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
                    c"script_name".as_ptr(),
                    Script::name(script.arrow()).base.ptr() as u32,
                );
                check_prop_u32(
                    *(*props.arrow()).properties.add(2),
                    c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
                    c"script_source".as_ptr(),
                    Script::source(script.arrow()).base.base.ptr() as u32,
                );
                let scope_info = SharedFunctionInfo::scope_info(shared_function_info.arrow());
                check_prop_u32(
                    *(*props.arrow()).properties.add(3),
                    c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
                    c"function_name".as_ptr(),
                    ScopeInfo::function_name(scope_info.arrow()).base.base.ptr() as u32,
                );
                check_prop_property_kind(
                    *(*props.arrow()).properties.add(6),
                    rt::EMPTY.as_ptr(),
                    c"function_character_offset".as_ptr(),
                    PropertyKind::Single,
                    1,
                );
                let function_character_offset = *(*props.arrow()).properties.add(6) as *const ObjectProperty;
                let _cmp = cmp_eq_impl_13::<usize, i32>((*function_character_offset).num_struct_fields, 2);
                rt::check!(_cmp, v8_fatal, c"function_character_offset.num_struct_fields == 2");
                check_struct_prop(
                    *(*function_character_offset).struct_fields.add(0),
                    c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
                    c"start".as_ptr(),
                    0,
                    0,
                    0,
                );
                check_struct_prop(
                    *(*function_character_offset).struct_fields.add(1),
                    c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
                    c"end".as_ptr(),
                    4,
                    0,
                    0,
                );
                let context_local_count = ScopeInfo::context_local_count(scope_info.arrow());
                let local_names = *(*props.arrow()).properties.add(4) as *const ObjectProperty;
                check_prop_property_kind(
                    local_names,
                    c"v8::internal::TaggedMember<v8::internal::String>".as_ptr(),
                    c"context_local_names".as_ptr(),
                    PropertyKind::ArrayOfKnownSize,
                    context_local_count as usize,
                );
                for local in 0..context_local_count {
                    check_eq_2!(*((*local_names).address as *mut u32).offset(local as isize), ScopeInfo::context_inlined_local_name(scope_info.arrow(), local).base.base.ptr() as u32, c"reinterpret_cast<i::Tagged_t*>(local_names.address)[local] == static_cast<i::Tagged_t>( scope_info->ContextInlinedLocalName(local).ptr())");
                }
                let local_infos = *(*props.arrow()).properties.add(5) as *const ObjectProperty;
                check_prop_property_kind(
                    local_infos,
                    c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
                    c"context_local_infos".as_ptr(),
                    PropertyKind::ArrayOfKnownSize,
                    context_local_count as usize,
                );
                check_eq_3!(
                    (*local_infos).address,
                    (*local_names).address.wrapping_add(context_local_count.wrapping_mul(TAGGED_SIZE) as usize),
                    c"local_infos.address == local_names.address + context_local_count * i::kTaggedSize"
                );
                // The shifts of these fields include the Smi tag.
                let smi_shift = SMI_TAG_SIZE + SMI_SHIFT_SIZE;
                check_struct_prop(
                    find_struct_field(local_infos, c"is_parameter".as_ptr()),
                    c"bool".as_ptr(),
                    c"is_parameter".as_ptr(),
                    0,
                    BIT_FIELD_SIZE_1 as u8,
                    (smi_shift + BIT_FIELD_SHIFT_6) as u8,
                );
                check_struct_prop(
                    find_struct_field(local_infos, c"parameter_number_or_position".as_ptr()),
                    c"uint32_t".as_ptr(),
                    c"parameter_number_or_position".as_ptr(),
                    0,
                    BIT_FIELD_SIZE_16 as u8,
                    (smi_shift + BIT_FIELD_SHIFT_7) as u8,
                );
                // These are Tagged too because they are stack slots.
                check_prop_usize(
                    *(*props.arrow()).properties.add(7),
                    c"v8::internal::Tagged<v8::internal::Object>".as_ptr(),
                    c"receiver".as_ptr(),
                    CommonFrameWithJSLinkage::receiver(js_frame as *const CommonFrameWithJSLinkage).base.ptr(),
                );
                let arguments = *(*props.arrow()).properties.add(8) as *const ObjectProperty;
                let argc: u32 = JavaScriptFrame::get_actual_argument_count(js_frame);
                check_prop_property_kind(
                    arguments,
                    c"v8::internal::Tagged<v8::internal::Object>".as_ptr(),
                    c"arguments".as_ptr(),
                    PropertyKind::ArrayOfKnownSize,
                    argc as usize,
                );
                for arg in 0..argc {
                    check_eq_3!(
                        *((*arguments).address as *mut usize).offset(arg as isize),
                        CommonFrameWithJSLinkage::get_parameter(
                            js_frame as *const CommonFrameWithJSLinkage,
                            arg as i32
                        )
                        .base
                        .ptr(),
                        c"reinterpret_cast<Address*>(arguments.address)[arg] == js_frame->GetParameter(arg).ptr()"
                    );
                }
            } else {
                let _cmp = cmp_eq_impl_13::<usize, i32>((*props.arrow()).num_properties, 0);
                rt::check!(_cmp, v8_fatal, c"props->num_properties == 0");
            }
            StackFrameIterator::advance(iter);
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn frame_iteration_check_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    frame_iteration_check(rt::same_bytes(p0), p1)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTestGetFrameStackTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DebugHelperTestGetFrameStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_native_data_property(
            Local::<ObjectTemplate>::arrow(&raw const obj) as *mut Template,
            Local::<Name>::from_local(v8_str(c"xxx".as_ptr())),
            Some(frame_iteration_check_plain),
            None,
            Local::<Data>::new(),
            NONE,
            SideEffectType::HasSideEffect,
            SideEffectType::HasSideEffect,
        );
        check!(Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(Local::<v8_object::Object>::arrow(&Context::global(LocalContext::arrow(env))), LocalContext::local(env), Local::<Value>::from_local(v8_str(c"obj".as_ptr())), Local::<Value>::from_local_object(MaybeLocal::<v8_object::Object>::to_local_checked(&mut ObjectTemplate::new_instance(Local::<ObjectTemplate>::arrow(&raw const obj), LocalContext::local(env)))))), c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
        // Cover matched, under-applied, and over-applied argument counts.
        MaybeLocal::<Value>::to_local_checked(&mut v8_script::Script::run(Local::<v8_script::Script>::arrow(&MaybeLocal::<v8_script::Script>::to_local_checked(&mut v8_script::Script::compile(LocalContext::local(env), v8_str(c"function exact(a) {  return obj.xxx;}function underapplied(a, b, c) {  return exact(40);}function overapplied(x) {  return underapplied(41);}overapplied(42, 43);".as_ptr()), std::ptr::null_mut::<ScriptOrigin>()))), LocalContext::local(env)));
    }
}

pub static DEBUG_HELPER_TEST_GET_FRAME_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_debug_helper_test_get_frame_stack_test_test_info() {
    *DEBUG_HELPER_TEST_GET_FRAME_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDebugHelperTestGetFrameStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DebugHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetFrameStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    642,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(), 642
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(), 642
            ),
            UniquePtrDebugHelperTestGetFrameStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DebugHelperTestGetFrameStackTest>>(TestFactoryImplVtable::<DebugHelperTestGetFrameStackTest>::new_debug_helper_test_get_frame_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugHelperTestGetFrameStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DEBUG_HELPER_TEST_GET_FRAME_STACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: DebugHelperTestGetFrameStackTestVtable {
        destroy: DebugHelperTestGetFrameStackTest::destroy,
        delete: |p0| unsafe {
            DebugHelperTestGetFrameStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugHelperTestGetFrameStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            context = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::i_isolate(context);
        let factory = isolate::Isolate::factory(isolate);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        let set = DirectHandle::<SmallOrderedHashSet>::from_handle(Factory::new_small_ordered_hash_set(
            factory,
            SMALL_ORDERED_HASH_SET_MIN_CAPACITY,
            AllocationType::Young,
        ));
        let number_of_buckets: usize = 2;
        let _cmp = cmp_eq_impl_13::<usize, i32>(
            number_of_buckets,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
        );
        rt::check!(_cmp, v8_fatal, c"number_of_buckets == set->NumberOfBuckets()");
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfElements()"
        );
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
        rt::scoped!(unique_ptr<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>, props = get_object_properties(HeapObject::ptr(set.arrow().arrow().arrow() as *const HeapObject), Some(read_memory_plain), &raw const heap_addresses, std::ptr::null::<i8>()));
        let _cmp = cmp_eq_impl_type_check_result((*props.arrow()).type_check_result, TypeCheckResult::UsedMap);
        rt::check!(_cmp, v8_fatal, c"props->type_check_result == d::TypeCheckResult::kUsedMap");
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            cmp_eq_impl_str((*props.arrow()).type_, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"v8::internal::SmallOrderedHashSet".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            })
        };
        rt::check!(_cmp, v8_fatal, c"props->type == std::string(\"v8::internal::SmallOrderedHashSet\")");
        // The variable-length tail (data, hash and chain tables) is not visible to
        // Torque and thus not reported by the debug helper.
        let _cmp = cmp_eq_impl_13::<usize, i32>((*props.arrow()).num_properties, 5);
        rt::check!(_cmp, v8_fatal, c"props->num_properties == 5");
        check_prop_property_kind(
            *(*props.arrow()).properties.add(0),
            c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
            c"map".as_ptr(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *(*props.arrow()).properties.add(1),
            c"uint8_t".as_ptr(),
            c"number_of_elements".as_ptr(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *(*props.arrow()).properties.add(2),
            c"uint8_t".as_ptr(),
            c"number_of_deleted_elements".as_ptr(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *(*props.arrow()).properties.add(3),
            c"uint8_t".as_ptr(),
            c"number_of_buckets".as_ptr(),
            PropertyKind::Single,
            1,
        );
        check_prop_property_kind(
            *(*props.arrow()).properties.add(4),
            c"uint8_t".as_ptr(),
            c"padding".as_ptr(),
            PropertyKind::ArrayOfKnownSize,
            1,
        );
    }
}

pub static DEBUG_HELPER_TEST_SMALL_ORDERED_HASH_SET_GET_OBJECT_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_debug_helper_test_small_ordered_hash_set_get_object_properties_test_test_info() {
    *DEBUG_HELPER_TEST_SMALL_ORDERED_HASH_SET_GET_OBJECT_PROPERTIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DebugHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedHashSetGetObjectProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    670,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(), 670
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(), 670
            ),
            UniquePtrDebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest>,
                >(TestFactoryImplVtable::<
                    DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest,
                >::new_debug_helper_test_small_ordered_hash_set_get_object_properties_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DEBUG_HELPER_TEST_SMALL_ORDERED_HASH_SET_GET_OBJECT_PROPERTIES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTestVtable {
        destroy: DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest::destroy,
        delete: |p0| unsafe {
            DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DebugHelperTestSmallOrderedHashSetGetObjectPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
