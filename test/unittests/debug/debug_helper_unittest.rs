// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/debug/debug-helper-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::strncmp;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_function_callback::PropertyCallbackInfo;
use crate::include::v8_internal::{IntToSmi, kSmiShiftSize, kSmiTagSize};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::{None_, side_effect_type};
use crate::include::v8_primitive::{
    Boolean, Name, Null, Primitive, String_, String__ExternalStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder, True, Undefined, new_string_type,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Template};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_31e4_431e4, __Cr_unique_ptr_3dab3, make_unique_T_712, unique_ptr_7091, unique_ptr_7ab6,
    unique_ptr_ee74,
};
use crate::lib::__vector::vector::vector_ReadOnlyPage_ptr;
use crate::lib::ios::hex;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{base_kShift_0b8df, base_kShift_1b599, base_kSize_3f5e2, base_kSize_617bb};
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, CmpGEImpl_usize_i32, V8_Fatal, base_CmpEQImpl_T_T_424_100d3, base_CmpEQImpl_T_T_424_16181,
    base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::common::globals::{
    OLD_SPACE, RO_SPACE, allocation_type, kSmallOrderedHashSetMinCapacity, kTaggedSize, kWeakHeapObjectMask,
};
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::execution::frames::{
    CommonFrameWithJSLinkage, JavaScriptFrame, StackFrame, StackFrameIterator, StackFrameIteratorBase,
    StackFrame_vtable,
};
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::ordered_hash_table::{SmallOrderedHashSet, SmallOrderedHashTableImpl};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_const_i8_ptr_string_ref;
use crate::test_::unittests::api::api_test_utils::{CompileRun, LocalContext, v8_str};
use crate::test_::unittests::copies::src::base::logging::CmpGEImpl_u16_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_8eb79;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithDefaultPlatformMixin, WithIsolateMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::tools::debug_helper::debug_helper::{
    DebugHelperObjectPropertiesResultDeleter, GetObjectProperties, GetStackFrame, HeapAddresses, MemoryAccessResult,
    ObjectPropertiesResult, ObjectProperty, PropertyBase, PropertyKind, StructProperty, memory_access_result,
    property_kind, type_check_result,
};
use rt::offset_of;

pub static memory_fail_start: rt::Global<usize> = rt::Global::new(0);

pub static memory_fail_end: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryFailureRegion {
    pub _empty: u8,
}

impl rt::Destroy for MemoryFailureRegion {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryFailureRegion) { MemoryFailureRegion::dtor(this) }
}

impl MemoryFailureRegion {
    #[inline]
    pub unsafe fn new(start: usize, end: usize) -> Self {
        let this = Self { _empty: 0 };
        *memory_fail_start.p() = start;
        *memory_fail_end.p() = end;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *memory_fail_start.p() = 0;
        *memory_fail_end.p() = 0;
    }
}

/// Implement the memory-reading callback. This one just fetches memory from the
/// current process, but a real implementation for a debugging extension would
/// fetch memory from the debuggee process or crash dump.
pub unsafe fn ReadMemory(address: usize, destination: *mut rt::c_void, byte_count: usize) -> MemoryAccessResult {
    if address >= *memory_fail_start.p() && address <= *memory_fail_end.p() {
        // Simulate failure to read debuggee memory.
        return memory_access_result::kAddressValidButInaccessible;
    }
    rt::memcpy(destination, address as *mut rt::c_void, byte_count);
    memory_access_result::kOk
}

pub unsafe fn CheckPropBase(property: *const PropertyBase, expected_type: *const i8, expected_name: *const i8) {
    rt::check!(
        !{
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"v8::internal::TaggedValue".as_ptr(), rt::zeroed!(allocator<i8>));
            !(op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), (*property).type_)
                || op_eq_i8_char_traits_i8_allocator_i8(
                    {
                        <basic_string<i8>>::ctor_0(t_2.p(), expected_type, rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    (*property).type_,
                ))
        },
        V8_Fatal,
        c"property.type == std::string(\"v8::internal::TaggedValue\") || property.type == std::string(expected_type)"
    );
    rt::check!(
        !{
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), expected_name, rt::zeroed!(allocator<i8>));
            !op_eq_i8_char_traits_i8_allocator_i8(t_3.live(), (*property).name)
        },
        V8_Fatal,
        c"property.name == std::string(expected_name)"
    );
}

pub unsafe fn CheckProp(
    property: *const ObjectProperty,
    expected_type: *const i8,
    expected_name: *const i8,
    expected_kind: PropertyKind,
    expected_num_values: usize,
) {
    CheckPropBase(property as *const PropertyBase, expected_type, expected_name);
    let _cmp = CmpEQImpl_usize_usize((*property).num_values, expected_num_values);
    rt::check!(_cmp, V8_Fatal, c"property.num_values == expected_num_values");
    rt::check!((*property).kind == expected_kind, V8_Fatal, c"property.kind == expected_kind");
}

pub unsafe fn CheckProp_i32(
    property: *const ObjectProperty,
    expected_type: *const i8,
    expected_name: *const i8,
    expected_value: i32,
) {
    CheckProp(property, expected_type, expected_name, property_kind::kSingle, 1);
    rt::check!(
        *((*property).address as *mut i32) == expected_value,
        V8_Fatal,
        c"*reinterpret_cast<TValue*>(property.address) == expected_value"
    );
}

pub unsafe fn CheckProp_u32(
    property: *const ObjectProperty,
    expected_type: *const i8,
    expected_name: *const i8,
    expected_value: u32,
) {
    CheckProp(property, expected_type, expected_name, property_kind::kSingle, 1);
    rt::check!(
        *((*property).address as *mut u32) == expected_value,
        V8_Fatal,
        c"*reinterpret_cast<TValue*>(property.address) == expected_value"
    );
}

pub unsafe fn CheckProp_usize(
    property: *const ObjectProperty,
    expected_type: *const i8,
    expected_name: *const i8,
    expected_value: usize,
) {
    CheckProp(property, expected_type, expected_name, property_kind::kSingle, 1);
    rt::check!(
        *((*property).address as *mut usize) == expected_value,
        V8_Fatal,
        c"*reinterpret_cast<TValue*>(property.address) == expected_value"
    );
}

pub unsafe fn StartsWith(full_string: *const basic_string<i8>, prefix: *const basic_string<i8>) -> bool {
    rt::temp!(t_1, basic_string<i8>);
    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
        t_1.p(),
        full_string,
        0,
        <basic_string<i8>>::__Cr_size_const_a6eef(prefix),
    );
    op_eq_i8_char_traits_i8_allocator_i8_string_ref(t_1.live(), prefix)
}

pub unsafe fn Contains(full_string: *const basic_string<i8>, substr: *const basic_string<i8>) -> bool {
    <basic_string<i8>>::find_string_ref(full_string, substr, 0) != usize::MAX
}

pub unsafe fn CheckStructProp(
    property: *const StructProperty,
    expected_type: *const i8,
    expected_name: *const i8,
    expected_offset: usize,
    expected_num_bits: u8,
    expected_shift_bits: u8,
) {
    CheckPropBase(property as *const PropertyBase, expected_type, expected_name);
    let _cmp = CmpEQImpl_usize_usize((*property).offset, expected_offset);
    rt::check!(_cmp, V8_Fatal, c"property.offset == expected_offset");
    let _cmp = base_CmpEQImpl_T_T_424_16181((*property).num_bits, expected_num_bits);
    rt::check!(_cmp, V8_Fatal, c"property.num_bits == expected_num_bits");
    let _cmp = base_CmpEQImpl_T_T_424_16181((*property).shift_bits, expected_shift_bits);
    rt::check!(_cmp, V8_Fatal, c"property.shift_bits == expected_shift_bits");
}

pub unsafe fn FindStructField(property: *const ObjectProperty, name: *const i8) -> *const StructProperty {
    let mut i: usize = 0;
    while i < (*property).num_struct_fields {
        if {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), name, rt::zeroed!(allocator<i8>));
            op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), (**(*property).struct_fields.add(i)).base.name)
        } {
            return *(*property).struct_fields.add(i);
        }
        i += 1;
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn FindProp(props: *const ObjectPropertiesResult, name: *mut basic_string<i8>) -> *const ObjectProperty {
    for i in 0..(*props).num_properties {
        if op_eq_i8_char_traits_i8_allocator_i8(name, (**(*props).properties.add(i)).base.name) {
            return *(*props).properties.add(i);
        }
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        V8_Fatal(
            c"Check failed: %s.".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"property '".as_ptr(), name);
                        t_2.live()
                    },
                    c"' not found".as_ptr(),
                );
                t_1.live()
            })),
        )
    }
}

pub unsafe fn ReadProp_u32(props: *const ObjectPropertiesResult, name: *mut basic_string<i8>) -> u32 {
    let prop: *const ObjectProperty = {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), name);
        FindProp(props, t_1.live())
    };
    *((*prop).address as *mut u32)
}

/// A simple implementation of ExternalStringResource that lets us control the
/// result of IsCacheable().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResource {
    pub base: String__ExternalStringResource,
    pub cacheable_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringResource_vtable {
    pub destroy: unsafe fn(*mut StringResource),
    pub delete: unsafe fn(*mut StringResource),
    pub IsCacheable: unsafe fn(*const StringResource) -> bool,
    pub Unaccount: unsafe fn(*mut StringResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const StringResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const StringResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut StringResource),
    pub Lock: unsafe fn(*const StringResource),
    pub Unlock: unsafe fn(*const StringResource),
    pub data: unsafe fn(*const StringResource) -> *const u16,
    pub length: unsafe fn(*const StringResource) -> usize,
}

pub static StringResource_VTABLE: rt::Const<(rt::VTable<StringResource_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringResource_vtable {
        destroy: StringResource::dtor,
        delete: |p0| unsafe {
            StringResource::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsCacheable: StringResource::IsCacheable,
        Unaccount: |p0, p1| unsafe {
            String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
        },
        EstimateMemoryUsage: |p0| unsafe {
            String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
        },
        EstimateSharedMemoryUsage: |p0, p1| unsafe {
            String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                p0 as *const String__ExternalStringResourceBase,
                p1,
            )
        },
        Dispose: |p0| unsafe {
            String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
        },
        Lock: |p0| unsafe { String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase) },
        Unlock: |p0| unsafe {
            String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
        },
        data: StringResource::data,
        length: StringResource::length,
    },
},));

impl StringResource {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }

    #[inline]
    pub unsafe fn new(cacheable: bool) -> Self {
        let mut this = Self { base: String__ExternalStringResource::new(), cacheable_: cacheable };
        this.base.base.vptr = &raw const StringResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (const { &rt::utf16::<6>("abcde") }).as_ptr() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { 5 }

    #[inline]
    pub unsafe fn IsCacheable(this: *const Self) -> bool { (*this).cacheable_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestDebugHelper {
    pub _empty: u8,
}

impl TestDebugHelper {
    #[inline]
    pub unsafe fn MetadataTableAddress() -> usize { MemoryChunk::MetadataTableAddress() as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTest_GetObjectProperties_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTest_GetObjectProperties_Test_vtable {
    pub destroy: unsafe fn(*mut DebugHelperTest_GetObjectProperties_Test),
    pub delete: unsafe fn(*mut DebugHelperTest_GetObjectProperties_Test),
    pub SetUp: unsafe fn(*mut DebugHelperTest_GetObjectProperties_Test),
    pub TearDown: unsafe fn(*mut DebugHelperTest_GetObjectProperties_Test),
    pub TestBody: unsafe fn(*mut DebugHelperTest_GetObjectProperties_Test),
    pub Setup: unsafe fn(*mut DebugHelperTest_GetObjectProperties_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugHelperTest_GetObjectProperties_Test_VTABLE: rt::Const<(
    rt::VTable<DebugHelperTest_GetObjectProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugHelperTest_GetObjectProperties_Test_vtable {
        destroy: DebugHelperTest_GetObjectProperties_Test::dtor,
        delete: |p0| unsafe {
            DebugHelperTest_GetObjectProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugHelperTest_GetObjectProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugHelperTest_GetObjectProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const DebugHelperTest_GetObjectProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        );
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::local!(context, LocalContext);
        LocalContext::ctor(
            context,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _context = rt::guard(context);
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
        let mut v = CompileRun(c"42".as_ptr());
        let mut o = Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const v) as *const Data, false);
        let mut props = GetObjectProperties(
            o.internal_op_deref_const_1a7e3().base.ptr(),
            Some(ReadMemory),
            &raw const heap_addresses,
            std::ptr::null::<i8>(),
        );
        let _props = rt::guard(&raw mut props);
        rt::check!(
            (*props.op_arrow()).type_check_result == type_check_result::kSmi,
            V8_Fatal,
            c"props->type_check_result == d::TypeCheckResult::kSmi"
        );
        rt::check!(
            !{
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"42 (0x2a)".as_ptr(), rt::zeroed!(allocator<i8>));
                !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), (*props.op_arrow()).brief)
            },
            V8_Fatal,
            c"props->brief == std::string(\"42 (0x2a)\")"
        );
        rt::check!(
            !{
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_2.p(), c"v8::internal::Smi".as_ptr(), rt::zeroed!(allocator<i8>));
                !op_eq_i8_char_traits_i8_allocator_i8(t_2.live(), (*props.op_arrow()).type_)
            },
            V8_Fatal,
            c"props->type == std::string(\"v8::internal::Smi\")"
        );
        let _cmp = CmpEQImpl_usize_i32((*props.op_arrow()).num_properties, 0);
        rt::check!(_cmp, V8_Fatal, c"props->num_properties == 0");
        v = CompileRun(c"[\"a\", \"bc\"]".as_ptr());
        o = Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const v) as *const Data, false);
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(o.internal_op_deref_const_1a7e3().base.ptr(), Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            (*props.op_arrow()).type_check_result == type_check_result::kUsedMap,
            V8_Fatal,
            c"props->type_check_result == d::TypeCheckResult::kUsedMap"
        );
        rt::check!(
            !{
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_3.p(), c"v8::internal::JSArray".as_ptr(), rt::zeroed!(allocator<i8>));
                !op_eq_i8_char_traits_i8_allocator_i8(t_3.live(), (*props.op_arrow()).type_)
            },
            V8_Fatal,
            c"props->type == std::string(\"v8::internal::JSArray\")"
        );
        let _cmp = CmpEQImpl_usize_i32((*props.op_arrow()).num_properties, 4);
        rt::check!(_cmp, V8_Fatal, c"props->num_properties == 4");
        CheckProp(
            *(*props.op_arrow()).properties.add(0),
            c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
            c"map".as_ptr(),
            property_kind::kSingle,
            1,
        );
        CheckProp(
            *(*props.op_arrow()).properties.add(1),
            c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
            c"properties_or_hash".as_ptr(),
            property_kind::kSingle,
            1,
        );
        CheckProp(
            *(*props.op_arrow()).properties.add(2),
            c"v8::internal::TaggedMember<v8::internal::FixedArrayBase>".as_ptr(),
            c"elements".as_ptr(),
            property_kind::kSingle,
            1,
        );
        CheckProp_u32(
            *(*props.op_arrow()).properties.add(3),
            c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
            c"length".as_ptr(),
            IntToSmi(2) as u32,
        );
        // We need to supply some valid address for decompression before reading the
        // elements from the JSArray.
        heap_addresses.any_heap_pointer = o.internal_op_deref_const_1a7e3().base.ptr();
        let properties_or_hash = *((**(*props.op_arrow()).properties.add(1)).address as *mut u32);
        let elements = *((**(*props.op_arrow()).properties.add(2)).address as *mut u32);
        // The properties_or_hash_code field should be an empty fixed array. Since
        // that is at a known offset, we should be able to detect it even without
        // any ability to read memory.
        {
            let _failure = rt::scoped(MemoryFailureRegion::new(0, usize::MAX));
            __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(properties_or_hash as usize, Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
            rt::check!(
                (*props.op_arrow()).type_check_result == type_check_result::kObjectPointerValidButInaccessible,
                V8_Fatal,
                c"props->type_check_result == d::TypeCheckResult::kObjectPointerValidButInaccessible"
            );
            rt::check!(
                !{
                    rt::temp!(t_4, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_4.p(),
                        c"v8::internal::HeapObject".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    !op_eq_i8_char_traits_i8_allocator_i8(t_4.live(), (*props.op_arrow()).type_)
                },
                V8_Fatal,
                c"props->type == std::string(\"v8::internal::HeapObject\")"
            );
            let _cmp = CmpEQImpl_usize_i32((*props.op_arrow()).num_properties, 1);
            rt::check!(_cmp, V8_Fatal, c"props->num_properties == 1");
            CheckProp(
                *(*props.op_arrow()).properties.add(0),
                c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
                c"map".as_ptr(),
                property_kind::kSingle,
                1,
            );
            // "maybe" prefix indicates that GetObjectProperties recognized the offset
            // within the page as matching a known object, but didn't know whether the
            // object is on the right page. This response can only happen in builds
            // without pointer compression, because otherwise heap addresses would be at
            // deterministic locations within the heap reservation.
            rt::check!(!{
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), (*props.op_arrow()).brief, rt::zeroed!(allocator<i8>));
                !StartsWith(t_5.live(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"EmptyFixedArray".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                })
            }, V8_Fatal, c"COMPRESS_POINTERS_BOOL ? StartsWith(props->brief, \"EmptyFixedArray\") : Contains(props->brief, \"maybe EmptyFixedArray\")");
            // Provide a heap first page so the API can be more sure.
            heap_addresses.read_only_space_first_page = ReadOnlySpace::FirstPageAddress(Heap::read_only_space(
                crate::src::execution::isolate::Isolate::heap(i_isolate),
            ));
            __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(properties_or_hash as usize, Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
            rt::check!(
                (*props.op_arrow()).type_check_result == type_check_result::kObjectPointerValidButInaccessible,
                V8_Fatal,
                c"props->type_check_result == d::TypeCheckResult::kObjectPointerValidButInaccessible"
            );
            rt::check!(
                !{
                    rt::temp!(t_7, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_7.p(),
                        c"v8::internal::HeapObject".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    !op_eq_i8_char_traits_i8_allocator_i8(t_7.live(), (*props.op_arrow()).type_)
                },
                V8_Fatal,
                c"props->type == std::string(\"v8::internal::HeapObject\")"
            );
            let _cmp = CmpEQImpl_usize_i32((*props.op_arrow()).num_properties, 1);
            rt::check!(_cmp, V8_Fatal, c"props->num_properties == 1");
            CheckProp(
                *(*props.op_arrow()).properties.add(0),
                c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
                c"map".as_ptr(),
                property_kind::kSingle,
                1,
            );
            rt::check!(
                !{
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_8.p(), (*props.op_arrow()).brief, rt::zeroed!(allocator<i8>));
                    !StartsWith(t_8.live(), {
                        <basic_string<i8>>::ctor_0(t_9.p(), c"EmptyFixedArray".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_9.live()
                    })
                },
                V8_Fatal,
                c"StartsWith(props->brief, \"EmptyFixedArray\")"
            );
        }
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(elements as usize, Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            (*props.op_arrow()).type_check_result == type_check_result::kUsedMap,
            V8_Fatal,
            c"props->type_check_result == d::TypeCheckResult::kUsedMap"
        );
        rt::check!(
            !{
                rt::temp!(t_10, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_10.p(), c"v8::internal::FixedArray".as_ptr(), rt::zeroed!(allocator<i8>));
                !op_eq_i8_char_traits_i8_allocator_i8(t_10.live(), (*props.op_arrow()).type_)
            },
            V8_Fatal,
            c"props->type == std::string(\"v8::internal::FixedArray\")"
        );
        let _cmp = CmpEQImpl_usize_i32((*props.op_arrow()).num_properties, 3);
        rt::check!(_cmp, V8_Fatal, c"props->num_properties == 3");
        let map_property = *(*props.op_arrow()).properties.add(0);
        let length_property = *(*props.op_arrow()).properties.add(1);
        let objects_property = *(*props.op_arrow()).properties.add(2);
        CheckProp(
            map_property,
            c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
            c"map".as_ptr(),
            property_kind::kSingle,
            1,
        );
        CheckProp_u32(length_property, c"uint32_t".as_ptr(), c"length".as_ptr(), 2);
        CheckProp(
            objects_property,
            c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
            c"objects".as_ptr(),
            property_kind::kArrayOfKnownSize,
            2,
        );
        // Get the second string value from the FixedArray.
        let second_string_address = *((*objects_property).address as *mut u32).add(1);
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(second_string_address as usize, Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            (*props.op_arrow()).type_check_result == type_check_result::kUsedMap,
            V8_Fatal,
            c"props->type_check_result == d::TypeCheckResult::kUsedMap"
        );
        rt::check!(
            !{
                rt::temp!(t_11, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_11.p(),
                    c"v8::internal::SeqOneByteString".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                !op_eq_i8_char_traits_i8_allocator_i8(t_11.live(), (*props.op_arrow()).type_)
            },
            V8_Fatal,
            c"props->type == std::string(\"v8::internal::SeqOneByteString\")"
        );
        let _cmp = CmpEQImpl_usize_i32((*props.op_arrow()).num_properties, 4);
        rt::check!(_cmp, V8_Fatal, c"props->num_properties == 4");
        CheckProp(
            *(*props.op_arrow()).properties.add(0),
            c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
            c"map".as_ptr(),
            property_kind::kSingle,
            1,
        );
        CheckProp(
            *(*props.op_arrow()).properties.add(1),
            c"uint32_t".as_ptr(),
            c"raw_hash_field".as_ptr(),
            property_kind::kSingle,
            1,
        );
        CheckProp_i32(*(*props.op_arrow()).properties.add(2), c"int32_t".as_ptr(), c"length".as_ptr(), 2);
        CheckProp(
            *(*props.op_arrow()).properties.add(3),
            c"char".as_ptr(),
            c"chars".as_ptr(),
            property_kind::kArrayOfKnownSize,
            2,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            strncmp(c"bc".as_ptr(), (**(*props.op_arrow()).properties.add(3)).address as *const i8, 2),
            0,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"strncmp(\"bc\", reinterpret_cast<const char*>(props->properties[3]->address), 2) == 0"
        );
        // Read the second string again, using a type hint instead of the map. All of
        // its properties should match what we read last time.
        let mut props2 =
            __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::new_157();
        let _props2 = rt::guard(&raw mut props2);
        {
            let mut heap_addresses_without_ro_space = heap_addresses;
            heap_addresses_without_ro_space.read_only_space_first_page = 0;
            let map_ptr = (**(*props.op_arrow()).properties.add(0)).address;
            let map_map_ptr = *(map_ptr as *mut u32) as usize;
            let map_address: usize = {
                (**(*rt::scoped(GetObjectProperties(
                    map_map_ptr,
                    Some(ReadMemory),
                    &raw const heap_addresses_without_ro_space,
                    std::ptr::null::<i8>(),
                ))
                .0
                .op_arrow())
                .properties
                .add(0))
                .address
            };
            let _failure_2 =
                rt::scoped(MemoryFailureRegion::new(map_address, map_address.wrapping_add(Map::kSize as usize)));
            __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props2, &mut rt::scoped(GetObjectProperties(second_string_address as usize, Some(ReadMemory), &raw const heap_addresses_without_ro_space, c"v8::internal::String".as_ptr())).0);
            // The first page of each heap space can be automatically detected when
            // pointer compression is active, so we expect to use known maps instead
            // of the type hint.
            let _cmp = base_CmpEQImpl_T_T_424_100d3(
                (*props2.op_arrow()).type_check_result,
                type_check_result::kKnownMapPointer,
            );
            rt::check!(_cmp, V8_Fatal, c"props2->type_check_result == d::TypeCheckResult::kKnownMapPointer");
            rt::check!(
                !{
                    rt::temp!(t_12, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_12.p(),
                        c"v8::internal::SeqOneByteString".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    !op_eq_i8_char_traits_i8_allocator_i8(t_12.live(), (*props2.op_arrow()).type_)
                },
                V8_Fatal,
                c"props2->type == std::string(\"v8::internal::SeqOneByteString\")"
            );
            let _cmp = CmpEQImpl_usize_i32((*props2.op_arrow()).num_properties, 4);
            rt::check!(_cmp, V8_Fatal, c"props2->num_properties == 4");
            CheckProp(
                *(*props2.op_arrow()).properties.add(3),
                c"char".as_ptr(),
                c"chars".as_ptr(),
                property_kind::kArrayOfKnownSize,
                2,
            );
            let _cmp = CmpEQImpl_usize_i32((*props2.op_arrow()).num_guessed_types, 0);
            rt::check!(_cmp, V8_Fatal, c"props2->num_guessed_types == 0");
            CheckProp_u32(
                *(*props2.op_arrow()).properties.add(0),
                c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
                c"map".as_ptr(),
                *((**(*props.op_arrow()).properties.add(0)).address as *mut u32),
            );
            CheckProp_i32(
                *(*props2.op_arrow()).properties.add(1),
                c"uint32_t".as_ptr(),
                c"raw_hash_field".as_ptr(),
                *((**(*props.op_arrow()).properties.add(1)).address as *mut i32),
            );
            CheckProp_i32(*(*props2.op_arrow()).properties.add(2), c"int32_t".as_ptr(), c"length".as_ptr(), 2);
        }
        // Try a weak reference.
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props2, &mut rt::scoped(GetObjectProperties(second_string_address as usize | kWeakHeapObjectMask, Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::local!(weak_ref_prefix, basic_string<i8>);
        <basic_string<i8>>::ctor_0(weak_ref_prefix, c"weak ref to ".as_ptr(), rt::zeroed!(allocator<i8>));
        let _weak_ref_prefix = rt::guard(weak_ref_prefix);
        rt::check!(
            !{
                rt::temp!(t_13, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_13.p(),
                    weak_ref_prefix,
                    (*props.op_arrow()).brief,
                );
                !op_eq_i8_char_traits_i8_allocator_i8(t_13.live(), (*props2.op_arrow()).brief)
            },
            V8_Fatal,
            c"weak_ref_prefix + props->brief == props2->brief"
        );
        rt::check!(
            (*props2.op_arrow()).type_check_result == type_check_result::kUsedMap,
            V8_Fatal,
            c"props2->type_check_result == d::TypeCheckResult::kUsedMap"
        );
        rt::check!(
            !{
                rt::temp!(t_14, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_14.p(),
                    c"v8::internal::SeqOneByteString".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                !op_eq_i8_char_traits_i8_allocator_i8(t_14.live(), (*props2.op_arrow()).type_)
            },
            V8_Fatal,
            c"props2->type == std::string(\"v8::internal::SeqOneByteString\")"
        );
        let _cmp = CmpEQImpl_usize_i32((*props2.op_arrow()).num_properties, 4);
        rt::check!(_cmp, V8_Fatal, c"props2->num_properties == 4");
        CheckProp_u32(
            *(*props2.op_arrow()).properties.add(0),
            c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
            c"map".as_ptr(),
            *((**(*props.op_arrow()).properties.add(0)).address as *mut u32),
        );
        CheckProp_u32(
            *(*props2.op_arrow()).properties.add(1),
            c"uint32_t".as_ptr(),
            c"raw_hash_field".as_ptr(),
            *((**(*props.op_arrow()).properties.add(1)).address as *mut u32),
        );
        CheckProp_i32(*(*props2.op_arrow()).properties.add(2), c"int32_t".as_ptr(), c"length".as_ptr(), 2);
        // Build a complicated string (multi-level cons with slices inside) to test
        // string printing.
        v = CompileRun(c"\n    const alphabet = \"abcdefghijklmnopqrstuvwxyz\";\n    alphabet.substr(3,20) + alphabet.toUpperCase().substr(5,15) + \"7\"".as_ptr());
        o = Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const v) as *const Data, false);
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(o.internal_op_deref_const_1a7e3().base.ptr(), Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            !{
                rt::temp!(t_15, basic_string<i8>);
                rt::temp!(t_16, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_15.p(), (*props.op_arrow()).brief, rt::zeroed!(allocator<i8>));
                !Contains(t_15.live(), {
                    <basic_string<i8>>::ctor_0(
                        t_16.p(),
                        c"\"defghijklmnopqrstuvwFGHIJKLMNOPQRST7\"".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_16.live()
                })
            },
            V8_Fatal,
            c"Contains(props->brief, \"\\\"defghijklmnopqrstuvwFGHIJKLMNOPQRST7\\\"\")"
        );
        // Cause a failure when reading the "second" pointer within the top-level
        // ConsString.
        {
            CheckProp(
                *(*props.op_arrow()).properties.add(4),
                c"v8::internal::TaggedMember<v8::internal::String>".as_ptr(),
                c"second".as_ptr(),
                property_kind::kSingle,
                1,
            );
            let second_address = (**(*props.op_arrow()).properties.add(4)).address;
            let _failure_3 = rt::scoped(MemoryFailureRegion::new(second_address, second_address.wrapping_add(4)));
            __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(o.internal_op_deref_const_1a7e3().base.ptr(), Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
            rt::check!(
                !{
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_18, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_17.p(), (*props.op_arrow()).brief, rt::zeroed!(allocator<i8>));
                    !Contains(t_17.live(), {
                        <basic_string<i8>>::ctor_0(
                            t_18.p(),
                            c"\"defghijklmnopqrstuvwFGHIJKLMNOPQRST...\"".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_18.live()
                    })
                },
                V8_Fatal,
                c"Contains(props->brief, \"\\\"defghijklmnopqrstuvwFGHIJKLMNOPQRST...\\\"\")"
            );
        }
        // Build a very long string.
        v = CompileRun(c"'a'.repeat(1000)".as_ptr());
        o = Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const v) as *const Data, false);
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(o.internal_op_deref_const_1a7e3().base.ptr(), Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            !{
                rt::temp!(t_19, basic_string<i8>);
                rt::temp!(t_22, basic_string<i8>);
                rt::temp!(t_21, basic_string<i8>);
                rt::temp!(t_20, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_19.p(), (*props.op_arrow()).brief, rt::zeroed!(allocator<i8>));
                !Contains(t_19.live(), {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_20.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_21.p(), c"\"".as_ptr(), {
                                <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                                    t_22.p(),
                                    80,
                                    b'a' as i8,
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_22.live()
                            });
                            t_21.live()
                        },
                        c"...\"".as_ptr(),
                    );
                    t_20.live()
                })
            },
            V8_Fatal,
            c"Contains(props->brief, \"\\\"\" + std::string(80, 'a') + \"...\\\"\")"
        );
        // GetObjectProperties can read cacheable external strings.
        heap_addresses.metadata_pointer_table = TestDebugHelper::MetadataTableAddress();
        let string_resource =
            rt::new_at(rt::operator_new(size_of::<StringResource>()) as *mut StringResource, StringResource::new(true));
        let mut cachable_external_string =
            String_::NewExternalTwoByte(isolate, string_resource as *mut String__ExternalStringResource);
        o = DirectHandle::<Object>::new_T_669::<crate::src::objects::string::String_>(
            Utils::OpenDirectHandle_String__ptr(
                Local::<String_>::op_deref(&MaybeLocal::<String_>::ToLocalChecked(&raw mut cachable_external_string)),
                false,
            ),
        );
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(o.internal_op_deref_const_1a7e3().base.ptr(), Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            !{
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_25, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_24.p(), (*props.op_arrow()).brief, rt::zeroed!(allocator<i8>));
                !Contains(t_24.live(), {
                    <basic_string<i8>>::ctor_0(t_25.p(), c"\"abcde\"".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_25.live()
                })
            },
            V8_Fatal,
            c"Contains(props->brief, \"\\\"abcde\\\"\")"
        );
        CheckProp(
            *(*props.op_arrow()).properties.add(5),
            c"char16_t".as_ptr(),
            c"raw_characters".as_ptr(),
            property_kind::kArrayOfKnownSize,
            StringResource::length(string_resource),
        );
        let _cmp = CmpEQImpl_usize_usize(
            (**(*props.op_arrow()).properties.add(5)).address,
            StringResource::data(string_resource) as usize,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"props->properties[5]->address == reinterpret_cast<uintptr_t>(string_resource->data())"
        );
        // GetObjectProperties cannot read uncacheable external strings.
        let mut external_string = String_::NewExternalTwoByte(
            isolate,
            rt::new_at(rt::operator_new(size_of::<StringResource>()) as *mut StringResource, StringResource::new(false))
                as *mut String__ExternalStringResource,
        );
        o = DirectHandle::<Object>::new_T_669::<crate::src::objects::string::String_>(
            Utils::OpenDirectHandle_String__ptr(
                Local::<String_>::op_deref(&MaybeLocal::<String_>::ToLocalChecked(&raw mut external_string)),
                false,
            ),
        );
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(o.internal_op_deref_const_1a7e3().base.ptr(), Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        let _cmp: bool = {
            rt::temp!(t_27, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_27.p(), (*props.op_arrow()).brief, rt::zeroed!(allocator<i8>));
            CmpEQImpl_usize_usize(
                <basic_string<i8>>::find_i8_ptr_usize_const(t_27.live(), c"\"".as_ptr(), 0),
                usize::MAX,
            )
        };
        rt::check!(_cmp, V8_Fatal, c"std::string(props->brief).find(\"\\\"\") == std::string::npos");
        // Build a basic JS object and get its properties.
        v = CompileRun(c"({a: 1, b: 2})".as_ptr());
        o = Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const v) as *const Data, false);
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(o.internal_op_deref_const_1a7e3().base.ptr(), Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        // Objects constructed from literals get their properties placed inline, so
        // the GetObjectProperties response should include an array.
        let prop: *const ObjectProperty = {
            rt::temp!(t_28, basic_string<i8>);
            FindProp(props.op_deref(), {
                <basic_string<i8>>::ctor_0(t_28.p(), c"in-object properties".as_ptr(), rt::zeroed!(allocator<i8>));
                t_28.live()
            })
        };
        CheckProp(
            prop,
            c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
            c"in-object properties".as_ptr(),
            property_kind::kArrayOfKnownSize,
            2,
        );
        // The second item in that array is the SMI value 2 from the object literal.
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props2, &mut rt::scoped(GetObjectProperties(*((*prop).address as *mut u32).add(1) as usize, Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            !{
                rt::temp!(t_29, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_29.p(), c"2 (0x2)".as_ptr(), rt::zeroed!(allocator<i8>));
                !op_eq_i8_char_traits_i8_allocator_i8(t_29.live(), (*props2.op_arrow()).brief)
            },
            V8_Fatal,
            c"props2->brief == std::string(\"2 (0x2)\")"
        );
        // Verify the result for a heap object field which is itself a struct: the
        // "entries" field on a DescriptorArray.
        // Start by getting the object's map and the map's descriptor array.
        let map_ptr: usize = {
            rt::temp!(t_30, basic_string<i8>);
            ReadProp_u32(props.op_deref(), {
                <basic_string<i8>>::ctor_0(t_30.p(), c"map".as_ptr(), rt::zeroed!(allocator<i8>));
                t_30.live()
            }) as usize
        };
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(map_ptr, Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        {
            rt::temp!(t_31, basic_string<i8>);
            rt::temp!(t_32, __Cr_unique_ptr_3dab3<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>);
            *t_32.p() = GetObjectProperties(
                ReadProp_u32(props.op_deref(), {
                    <basic_string<i8>>::ctor_0(t_31.p(), c"instance_descriptors".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_31.live()
                }) as usize,
                Some(ReadMemory),
                &raw const heap_addresses,
                std::ptr::null::<i8>(),
            );
            __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, t_32.live());
        }
        let _cmp = CmpEQImpl_usize_i32((*props.op_arrow()).num_properties, 6);
        rt::check!(_cmp, V8_Fatal, c"props->num_properties == false ? 7 : 6");
        // It should have at least two descriptors (possibly plus slack).
        CheckProp(
            *(*props.op_arrow()).properties.add(1),
            c"uint16_t".as_ptr(),
            c"number_of_all_descriptors".as_ptr(),
            property_kind::kSingle,
            1,
        );
        let number_of_all_descriptors = *((**(*props.op_arrow()).properties.add(1)).address as *mut u16);
        let _cmp = CmpGEImpl_u16_i32(number_of_all_descriptors, 2);
        rt::check!(_cmp, V8_Fatal, c"number_of_all_descriptors >= 2");
        // The "entries" property should describe the struct layout for each
        // element in the array.
        let descriptor_idx: i32 = 5;
        let descriptors = *(*props.op_arrow()).properties.offset(descriptor_idx as isize) as *const ObjectProperty;
        // No C++ type is reported directly because there may not be an actual C++
        // struct with this layout, hence the empty string in this check.
        CheckProp(
            descriptors,
            /* type= */ rt::EMPTY.as_ptr(),
            c"entries".as_ptr(),
            property_kind::kArrayOfKnownSize,
            number_of_all_descriptors as usize,
        );
        let _cmp = CmpEQImpl_usize_i32((*descriptors).size, 3 * kTaggedSize);
        rt::check!(_cmp, V8_Fatal, c"descriptors.size == 3 * i::kTaggedSize");
        let _cmp = CmpEQImpl_usize_i32((*descriptors).num_struct_fields, 3);
        rt::check!(_cmp, V8_Fatal, c"descriptors.num_struct_fields == 3");
        CheckStructProp(
            *(*descriptors).struct_fields.add(0),
            c"v8::internal::TaggedMember<v8::internal::PrimitiveHeapObject>".as_ptr(),
            c"key".as_ptr(),
            (0 * kTaggedSize) as usize,
            0,
            0,
        );
        CheckStructProp(
            *(*descriptors).struct_fields.add(1),
            c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
            c"details".as_ptr(),
            (1 * kTaggedSize) as usize,
            0,
            0,
        );
        CheckStructProp(
            *(*descriptors).struct_fields.add(2),
            c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
            c"value".as_ptr(),
            (2 * kTaggedSize) as usize,
            0,
            0,
        );
        // Build a basic JS function and get its properties. This will allow us to
        // exercise bitfield functionality.
        v = CompileRun(c"(function () {})".as_ptr());
        o = Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const v) as *const Data, false);
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(o.internal_op_deref_const_1a7e3().base.ptr(), Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        {
            rt::temp!(t_33, basic_string<i8>);
            rt::temp!(t_34, __Cr_unique_ptr_3dab3<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>);
            *t_34.p() = GetObjectProperties(
                ReadProp_u32(props.op_deref(), {
                    <basic_string<i8>>::ctor_0(t_33.p(), c"shared_function_info".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_33.live()
                }) as usize,
                Some(ReadMemory),
                &raw const heap_addresses,
                std::ptr::null::<i8>(),
            );
            __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, t_34.live());
        }
        let flags: *const ObjectProperty = {
            rt::temp!(t_35, basic_string<i8>);
            FindProp(props.op_deref(), {
                <basic_string<i8>>::ctor_0(t_35.p(), c"flags".as_ptr(), rt::zeroed!(allocator<i8>));
                t_35.live()
            })
        };
        let _cmp = CmpGEImpl_usize_i32((*flags).num_struct_fields, 3);
        rt::check!(_cmp, V8_Fatal, c"flags.num_struct_fields >= 3");
        CheckStructProp(*(*flags).struct_fields.add(0), c"FunctionKind".as_ptr(), c"function_kind".as_ptr(), 0, 5, 0);
        CheckStructProp(*(*flags).struct_fields.add(1), c"bool".as_ptr(), c"is_native".as_ptr(), 0, 1, 5);
        CheckStructProp(*(*flags).struct_fields.add(2), c"bool".as_ptr(), c"is_strict".as_ptr(), 0, 1, 6);
        // Get data about a different bitfield struct which is contained within a smi.
        v = CompileRun(c"Promise.resolve(42)".as_ptr());
        o = Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const v) as *const Data, false);
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(o.internal_op_deref_const_1a7e3().base.ptr(), Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        let promise_flags: *const ObjectProperty = {
            rt::temp!(t_36, basic_string<i8>);
            FindProp(props.op_deref(), {
                <basic_string<i8>>::ctor_0(t_36.p(), c"flags".as_ptr(), rt::zeroed!(allocator<i8>));
                t_36.live()
            })
        };
        let _cmp = CmpEQImpl_usize_i32((*promise_flags).num_struct_fields, 5);
        rt::check!(_cmp, V8_Fatal, c"promise_flags.num_struct_fields == 5");
        CheckStructProp(
            *(*promise_flags).struct_fields.add(0),
            c"Promise::PromiseState".as_ptr(),
            c"status".as_ptr(),
            0,
            2,
            (kSmiTagSize + kSmiShiftSize + 0) as u8,
        );
        CheckStructProp(
            *(*promise_flags).struct_fields.add(1),
            c"bool".as_ptr(),
            c"is_native_resolver_invoked".as_ptr(),
            0,
            1,
            (kSmiTagSize + kSmiShiftSize + 2) as u8,
        );
        CheckStructProp(
            *(*promise_flags).struct_fields.add(2),
            c"bool".as_ptr(),
            c"has_handler".as_ptr(),
            0,
            1,
            (kSmiTagSize + kSmiShiftSize + 3) as u8,
        );
        CheckStructProp(
            *(*promise_flags).struct_fields.add(3),
            c"bool".as_ptr(),
            c"is_silent".as_ptr(),
            0,
            1,
            (kSmiTagSize + kSmiShiftSize + 4) as u8,
        );
        CheckStructProp(
            *(*promise_flags).struct_fields.add(4),
            c"uint32_t".as_ptr(),
            c"async_task_id".as_ptr(),
            0,
            26,
            (kSmiTagSize + kSmiShiftSize + 5) as u8,
        );
        // Get data about trusted objects with protected fields.
        // TODO(ishell): add debug-helper support for trusted objects, currently
        // it uses the main cage's base to decompresses protected fields.
    }
}

pub static DebugHelperTest_GetObjectProperties_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DebugHelperTest_GetObjectProperties_Test_test_info_() {
    *DebugHelperTest_GetObjectProperties_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ee74);
            <basic_string<i8>>::ctor_0(t_1.p(), c"DebugHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GetObjectProperties".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_8eb79(),
                SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(),
                    151,
                ),
                SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(),
                    151,
                ),
                unique_ptr_ee74::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<DebugHelperTest_GetObjectProperties_Test>>(
                        TestFactoryImpl::<DebugHelperTest_GetObjectProperties_Test>::internal_new_a3a41(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DebugHelperTest_GetObjectProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test_vtable {
    pub destroy: unsafe fn(*mut DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test),
    pub delete: unsafe fn(*mut DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test),
    pub SetUp: unsafe fn(*mut DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test),
    pub TearDown: unsafe fn(*mut DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test),
    pub TestBody: unsafe fn(*mut DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test),
    pub Setup: unsafe fn(
        *mut DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test_VTABLE: rt::Const<(
    rt::VTable<DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test_vtable {
        destroy: DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test::dtor,
        delete: |p0| unsafe {
            DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        );
        let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::local!(context, LocalContext);
        LocalContext::ctor(
            context,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _context = rt::guard(context);
        let heap = crate::src::execution::isolate::Isolate::heap(i_isolate);
        // The debug helper uses the undefined value (which is supposed to be in
        // read-only space) and the empty script (which is in old space)
        // as reference objects to locate the first pages of the spaces.
        // If the heap setup moves these reference objects, update the debug
        // helper.
        let undefined_value = Cast_HeapObject_Object_Tagged(
            Utils::OpenDirectHandle_Primitive_ptr(Local::<Primitive>::op_deref(&Undefined(isolate)), false)
                .internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        );
        // No public API hands out a startup object that lives in old space.
        let empty_script = Heap::empty_script(heap).base;
        rt::check!(
            BasePage::Contains(
                *vector_ReadOnlyPage_ptr::front_const(ReadOnlySpace::pages(Heap::read_only_space(heap)))
                    as *const BasePage,
                undefined_value.address()
            ),
            V8_Fatal,
            c"heap->read_only_space()->pages().front()->Contains( undefined_value.address())"
        );
        let this_1 = Heap::old_space(heap) as *mut PagedSpaceBase;
        rt::check!(
            BasePage::Contains(PagedSpaceBase::first_page(this_1) as *const BasePage, empty_script.address()),
            V8_Fatal,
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
        let true_value = Cast_HeapObject_Object_Tagged(
            Utils::OpenDirectHandle_Primitive_ptr(
                Local::<Boolean>::op_deref(&True(isolate)) as *const Primitive,
                false,
            )
            .internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        );
        let null_value = Cast_HeapObject_Object_Tagged(
            Utils::OpenDirectHandle_Primitive_ptr(Local::<Primitive>::op_deref(&Null(isolate)), false)
                .internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        );
        let mut props = GetObjectProperties(
            true_value.base.ptr(),
            Some(ReadMemory),
            &raw const heap_addresses,
            std::ptr::null::<i8>(),
        );
        let _props = rt::guard(&raw mut props);
        rt::check!(
            !{
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_2.p(), (*props.op_arrow()).brief, rt::zeroed!(allocator<i8>));
                !StartsWith(t_2.live(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"TrueValue".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                })
            },
            V8_Fatal,
            c"StartsWith(props->brief, \"TrueValue\")"
        );
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(null_value.base.ptr(), Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            !{
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_4.p(), (*props.op_arrow()).brief, rt::zeroed!(allocator<i8>));
                !StartsWith(t_4.live(), {
                    <basic_string<i8>>::ctor_0(t_5.p(), c"NullValue".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                })
            },
            V8_Fatal,
            c"StartsWith(props->brief, \"NullValue\")"
        );
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(empty_script.base.ptr(), Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::check!(
            !{
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_6.p(), (*props.op_arrow()).brief, rt::zeroed!(allocator<i8>));
                !StartsWith(t_6.live(), {
                    <basic_string<i8>>::ctor_0(t_7.p(), c"EmptyScript".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_7.live()
                })
            },
            V8_Fatal,
            c"StartsWith(props->brief, \"EmptyScript\")"
        );
        // A new string should live in neither read-only space nor old space, except
        // in single-generation builds.
        let string = Utils::OpenDirectHandle_String__ptr(
            Local::<String_>::op_deref(&String_::NewFromUtf8Literal_i8_array_ref::<12, 12>(
                isolate,
                rt::literal(b"test string\0"),
                new_string_type::kNormal,
            )),
            false,
        )
        .internal_op_deref_const_6bcd5();
        rt::check!(!Heap::InSpace(heap, string.base, RO_SPACE), V8_Fatal, c"!heap->InSpace(string, RO_SPACE)");
        rt::check!(
            FlagValues::single_generation.to_bool() || !Heap::InSpace(heap, string.base, OLD_SPACE),
            V8_Fatal,
            c"v8_flags.single_generation || !heap->InSpace(string, OLD_SPACE)"
        );
        __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::op_assign_ObjectPropertiesResultPtr_ref(&raw mut props, &mut rt::scoped(GetObjectProperties(string.base.base.ptr(), Some(ReadMemory), &raw const heap_addresses, std::ptr::null::<i8>())).0);
        rt::local!(expected, stringstream);
        stringstream::ctor(expected);
        let _expected = rt::guard(expected);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                ostream::__Cr_op_shl_fn_912af(
                    op_shl_char_traits_i8_i8_ptr(
                        (expected as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
                rt::temp!(t_8, basic_string<i8>);
                stringstream::str__const(t_8.p(), expected);
                !op_eq_i8_char_traits_i8_allocator_i8(t_8.live(), (*props.op_arrow()).brief)
            },
            V8_Fatal,
            c"expected.str() == props->brief"
        );
    }
}

pub static DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test_test_info_() {
    *DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7091);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DebugHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetObjectPropertiesWithOnlyIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(),
                503,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(),
                503,
            ),
            unique_ptr_7091::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test>>(
                    TestFactoryImpl::<DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test>::internal_new_2ac5d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugHelperTest_GetObjectPropertiesWithOnlyIsolate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

pub unsafe fn FrameIterationCheck(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    rt::local!(iter, StackFrameIterator);
    StackFrameIterator::ctor(
        iter,
        PropertyCallbackInfo::<Value>::GetIsolate::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut crate::src::execution::isolate::Isolate,
    );
    let mut i: i32 = 0;
    while !StackFrameIteratorBase::done(iter as *const StackFrameIteratorBase) {
        {
            let frame = StackFrameIterator::frame(iter);
            rt::check!(
                i != 0 || ((**(frame as *const *const StackFrame_vtable)).type_)(frame) == StackFrame::EXIT,
                V8_Fatal,
                c"i != 0 || (frame->type() == i::StackFrame::EXIT)"
            );
            let mut props = GetStackFrame(StackFrame::fp(frame), Some(ReadMemory));
            let _props = rt::guard(&raw mut props);
            if StackFrame::is_javascript(frame) {
                let js_frame = JavaScriptFrame::cast(frame);
                let _cmp = CmpEQImpl_usize_i32((*props.op_arrow()).num_properties, 9);
                rt::check!(_cmp, V8_Fatal, c"props->num_properties == 9");
                let js_function: internal_Tagged_c3d49<JSFunction> = JavaScriptFrame::function(js_frame);
                // This one is Tagged, not TaggedMember, because it's from the stack.
                CheckProp_usize(
                    *(*props.op_arrow()).properties.add(0),
                    c"v8::internal::Tagged<v8::internal::JSFunction>".as_ptr(),
                    c"currently_executing_jsfunction".as_ptr(),
                    js_function.base.base.ptr(),
                );
                let shared_function_info = JSFunction::shared(js_function.op_arrow());
                let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(shared_function_info.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
                CheckProp_u32(
                    *(*props.op_arrow()).properties.add(1),
                    c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
                    c"script_name".as_ptr(),
                    Script::name(script.op_arrow()).base.ptr() as u32,
                );
                CheckProp_u32(
                    *(*props.op_arrow()).properties.add(2),
                    c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
                    c"script_source".as_ptr(),
                    Script::source(script.op_arrow()).base.base.ptr() as u32,
                );
                let scope_info = SharedFunctionInfo::scope_info(shared_function_info.op_arrow());
                CheckProp_u32(
                    *(*props.op_arrow()).properties.add(3),
                    c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
                    c"function_name".as_ptr(),
                    ScopeInfo::FunctionName(scope_info.op_arrow()).base.base.ptr() as u32,
                );
                CheckProp(
                    *(*props.op_arrow()).properties.add(6),
                    rt::EMPTY.as_ptr(),
                    c"function_character_offset".as_ptr(),
                    property_kind::kSingle,
                    1,
                );
                let function_character_offset = *(*props.op_arrow()).properties.add(6) as *const ObjectProperty;
                let _cmp = CmpEQImpl_usize_i32((*function_character_offset).num_struct_fields, 2);
                rt::check!(_cmp, V8_Fatal, c"function_character_offset.num_struct_fields == 2");
                CheckStructProp(
                    *(*function_character_offset).struct_fields.add(0),
                    c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
                    c"start".as_ptr(),
                    0,
                    0,
                    0,
                );
                CheckStructProp(
                    *(*function_character_offset).struct_fields.add(1),
                    c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
                    c"end".as_ptr(),
                    4,
                    0,
                    0,
                );
                let context_local_count = ScopeInfo::ContextLocalCount(scope_info.op_arrow());
                let local_names = *(*props.op_arrow()).properties.add(4) as *const ObjectProperty;
                CheckProp(
                    local_names,
                    c"v8::internal::TaggedMember<v8::internal::String>".as_ptr(),
                    c"context_local_names".as_ptr(),
                    property_kind::kArrayOfKnownSize,
                    context_local_count as usize,
                );
                for local in 0..context_local_count {
                    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                        *((*local_names).address as *mut u32).offset(local as isize),
                        ScopeInfo::ContextInlinedLocalName(scope_info.op_arrow(), local).base.base.ptr() as u32,
                    );
                    rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<i::Tagged_t*>(local_names.address)[local] == static_cast<i::Tagged_t>( scope_info->ContextInlinedLocalName(local).ptr())");
                }
                let local_infos = *(*props.op_arrow()).properties.add(5) as *const ObjectProperty;
                CheckProp(
                    local_infos,
                    c"v8::internal::TaggedMember<v8::internal::Object>".as_ptr(),
                    c"context_local_infos".as_ptr(),
                    property_kind::kArrayOfKnownSize,
                    context_local_count as usize,
                );
                let _cmp = CmpEQImpl_usize_usize(
                    (*local_infos).address,
                    (*local_names).address.wrapping_add(context_local_count.wrapping_mul(kTaggedSize) as usize),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"local_infos.address == local_names.address + context_local_count * i::kTaggedSize"
                );
                // The shifts of these fields include the Smi tag.
                let smi_shift = kSmiTagSize + kSmiShiftSize;
                CheckStructProp(
                    FindStructField(local_infos, c"is_parameter".as_ptr()),
                    c"bool".as_ptr(),
                    c"is_parameter".as_ptr(),
                    0,
                    base_kSize_617bb as u8,
                    (smi_shift + base_kShift_1b599) as u8,
                );
                CheckStructProp(
                    FindStructField(local_infos, c"parameter_number_or_position".as_ptr()),
                    c"uint32_t".as_ptr(),
                    c"parameter_number_or_position".as_ptr(),
                    0,
                    base_kSize_3f5e2 as u8,
                    (smi_shift + base_kShift_0b8df) as u8,
                );
                // These are Tagged too because they are stack slots.
                CheckProp_usize(
                    *(*props.op_arrow()).properties.add(7),
                    c"v8::internal::Tagged<v8::internal::Object>".as_ptr(),
                    c"receiver".as_ptr(),
                    CommonFrameWithJSLinkage::receiver(js_frame as *const CommonFrameWithJSLinkage).base.ptr(),
                );
                let arguments = *(*props.op_arrow()).properties.add(8) as *const ObjectProperty;
                let argc: u32 = JavaScriptFrame::GetActualArgumentCount(js_frame);
                CheckProp(
                    arguments,
                    c"v8::internal::Tagged<v8::internal::Object>".as_ptr(),
                    c"arguments".as_ptr(),
                    property_kind::kArrayOfKnownSize,
                    argc as usize,
                );
                for arg in 0..argc {
                    let _cmp = CmpEQImpl_usize_usize(
                        *((*arguments).address as *mut usize).offset(arg as isize),
                        CommonFrameWithJSLinkage::GetParameter(js_frame as *const CommonFrameWithJSLinkage, arg as i32)
                            .base
                            .ptr(),
                    );
                    rt::check!(
                        _cmp,
                        V8_Fatal,
                        c"reinterpret_cast<Address*>(arguments.address)[arg] == js_frame->GetParameter(arg).ptr()"
                    );
                }
            } else {
                let _cmp = CmpEQImpl_usize_i32((*props.op_arrow()).num_properties, 0);
                rt::check!(_cmp, V8_Fatal, c"props->num_properties == 0");
            }
            StackFrameIterator::Advance(iter);
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn FrameIterationCheck_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    FrameIterationCheck(rt::same_bytes(p0), p1)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTest_GetFrameStack_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTest_GetFrameStack_Test_vtable {
    pub destroy: unsafe fn(*mut DebugHelperTest_GetFrameStack_Test),
    pub delete: unsafe fn(*mut DebugHelperTest_GetFrameStack_Test),
    pub SetUp: unsafe fn(*mut DebugHelperTest_GetFrameStack_Test),
    pub TearDown: unsafe fn(*mut DebugHelperTest_GetFrameStack_Test),
    pub TestBody: unsafe fn(*mut DebugHelperTest_GetFrameStack_Test),
    pub Setup: unsafe fn(*mut DebugHelperTest_GetFrameStack_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugHelperTest_GetFrameStack_Test_VTABLE: rt::Const<(
    rt::VTable<DebugHelperTest_GetFrameStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugHelperTest_GetFrameStack_Test_vtable {
        destroy: DebugHelperTest_GetFrameStack_Test::dtor,
        delete: |p0| unsafe {
            DebugHelperTest_GetFrameStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugHelperTest_GetFrameStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugHelperTest_GetFrameStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const DebugHelperTest_GetFrameStack_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        let isolate = LocalContext::isolate(env);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let obj = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
        Template::SetNativeDataProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const obj) as *mut Template,
            Local::<Name>::new_T_373::<String_>(v8_str(c"xxx".as_ptr())),
            Some(FrameIterationCheck_plain),
            None,
            Local::<Data>::new(),
            None_,
            side_effect_type::kHasSideEffect,
            side_effect_type::kHasSideEffect,
        );
        rt::check!(Maybe::<bool>::v8_FromJust_d919d(&mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(LocalContext::op_arrow(env))), LocalContext::local(env), Local::<Value>::new_T_373::<String_>(v8_str(c"obj".as_ptr())), Local::<Value>::new_T_373::<crate::include::v8_object::Object>(MaybeLocal::<crate::include::v8_object::Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(Local::<ObjectTemplate>::op_arrow(&raw const obj), LocalContext::local(env)))))), V8_Fatal, c"env->Global() ->Set(env.local(), v8_str(\"obj\"), obj->NewInstance(env.local()).ToLocalChecked()) .FromJust()");
        // Cover matched, under-applied, and over-applied argument counts.
        MaybeLocal::<Value>::ToLocalChecked(&mut crate::include::v8_script::Script::Run(Local::<crate::include::v8_script::Script>::op_arrow(&MaybeLocal::<crate::include::v8_script::Script>::ToLocalChecked(&mut crate::include::v8_script::Script::Compile(LocalContext::local(env), v8_str(c"function exact(a) {  return obj.xxx;}function underapplied(a, b, c) {  return exact(40);}function overapplied(x) {  return underapplied(41);}overapplied(42, 43);".as_ptr()), std::ptr::null_mut::<ScriptOrigin>()))), LocalContext::local(env)));
    }
}

pub static DebugHelperTest_GetFrameStack_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DebugHelperTest_GetFrameStack_Test_test_info_() {
    *DebugHelperTest_GetFrameStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ab6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DebugHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetFrameStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(),
                642,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(),
                642,
            ),
            unique_ptr_7ab6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DebugHelperTest_GetFrameStack_Test>>(TestFactoryImpl::<
                    DebugHelperTest_GetFrameStack_Test,
                >::internal_new_c5442(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugHelperTest_GetFrameStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test_vtable {
    pub destroy: unsafe fn(*mut DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test),
    pub delete: unsafe fn(*mut DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test),
    pub SetUp: unsafe fn(*mut DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test),
    pub TearDown: unsafe fn(*mut DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test),
    pub TestBody: unsafe fn(*mut DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test),
    pub Setup: unsafe fn(
        *mut DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test_VTABLE: rt::Const<(
    rt::VTable<DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test_vtable {
        destroy: DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test::dtor,
        delete: |p0| unsafe {
            DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(context, LocalContext);
        LocalContext::ctor(
            context,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _context = rt::guard(context);
        let isolate = LocalContext::i_isolate(context);
        let factory = crate::src::execution::isolate::Isolate::factory(isolate);
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        let set = DirectHandle::<SmallOrderedHashSet>::internal_new_T_674_f08ef(Factory::NewSmallOrderedHashSet(
            factory,
            kSmallOrderedHashSetMinCapacity,
            allocation_type::kYoung,
        ));
        let number_of_buckets: usize = 2;
        let _cmp = CmpEQImpl_usize_i32(
            number_of_buckets,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_buckets == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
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
        let mut props = GetObjectProperties(
            HeapObject::ptr(set.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            Some(ReadMemory),
            &raw const heap_addresses,
            std::ptr::null::<i8>(),
        );
        let _props = rt::guard(&raw mut props);
        let _cmp = base_CmpEQImpl_T_T_424_100d3((*props.op_arrow()).type_check_result, type_check_result::kUsedMap);
        rt::check!(_cmp, V8_Fatal, c"props->type_check_result == d::TypeCheckResult::kUsedMap");
        let _cmp: bool = {
            rt::temp!(t_1, basic_string<i8>);
            CmpEQImpl_const_i8_ptr_string_ref((*props.op_arrow()).type_, {
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"v8::internal::SmallOrderedHashSet".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_1.live()
            })
        };
        rt::check!(_cmp, V8_Fatal, c"props->type == std::string(\"v8::internal::SmallOrderedHashSet\")");
        // The variable-length tail (data, hash and chain tables) is not visible to
        // Torque and thus not reported by the debug helper.
        let _cmp = CmpEQImpl_usize_i32((*props.op_arrow()).num_properties, 5);
        rt::check!(_cmp, V8_Fatal, c"props->num_properties == 5");
        CheckProp(
            *(*props.op_arrow()).properties.add(0),
            c"v8::internal::TaggedMember<v8::internal::Map>".as_ptr(),
            c"map".as_ptr(),
            property_kind::kSingle,
            1,
        );
        CheckProp(
            *(*props.op_arrow()).properties.add(1),
            c"uint8_t".as_ptr(),
            c"number_of_elements".as_ptr(),
            property_kind::kSingle,
            1,
        );
        CheckProp(
            *(*props.op_arrow()).properties.add(2),
            c"uint8_t".as_ptr(),
            c"number_of_deleted_elements".as_ptr(),
            property_kind::kSingle,
            1,
        );
        CheckProp(
            *(*props.op_arrow()).properties.add(3),
            c"uint8_t".as_ptr(),
            c"number_of_buckets".as_ptr(),
            property_kind::kSingle,
            1,
        );
        CheckProp(
            *(*props.op_arrow()).properties.add(4),
            c"uint8_t".as_ptr(),
            c"padding".as_ptr(),
            property_kind::kArrayOfKnownSize,
            1,
        );
    }
}

pub static DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test_test_info_() {
    *DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_31e4_431e4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DebugHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashSetGetObjectProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(),
                670,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/debug/debug-helper-unittest.cc".as_ptr(),
                670,
            ),
            __Cr_unique_ptr_31e4_431e4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test>,
                >(TestFactoryImpl::<
                    DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test,
                >::internal_new_eed17());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DebugHelperTest_SmallOrderedHashSetGetObjectProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}
