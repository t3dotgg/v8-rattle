// Copyright 2012 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/strings/strings-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_primitive;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_internal::MB;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope, ResourceConstraints, UseCounterFeature};
use crate::include::v8_json::JSON;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalOneByteStringResourceVtable, ExternalStringResource,
    ExternalStringResourceBase, ExternalStringResourceBaseVtable, ExternalStringResourceVtable, Int32, Integer,
    NewStringType, SharedMemoryUsageRecorder, Utf8Value, WriteFlags,
};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrArrayBufferAllocator, UniquePtrStringsTestArrayIndexHashRoundTripTest,
    UniquePtrStringsTestCachedHashOverflowTest, UniquePtrStringsTestCheckCachedDataInternalExternalUncachedStringTest,
    UniquePtrStringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest,
    UniquePtrStringsTestConsStringWithEmptyFirstFlattenTest, UniquePtrStringsTestCountBreakIteratorTest,
    UniquePtrStringsTestDeepOneByteTest, UniquePtrStringsTestExternalShortStringAddTest,
    UniquePtrStringsTestExternalStringIndexOfTest, UniquePtrStringsTestExternalizeDuringJsonStringifyTest,
    UniquePtrStringsTestFormatMessageTest, UniquePtrStringsTestHashArrayIndexStringsTest,
    UniquePtrStringsTestInternalizeExternalStringTest,
    UniquePtrStringsTestInternalizeExternalStringTwoByteOneByteContentTest,
    UniquePtrStringsTestInternalizeExternalStringTwoByteTest,
    UniquePtrStringsTestInternalizeExternalStringUncachedWithCopyTest,
    UniquePtrStringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest,
    UniquePtrStringsTestInternalizeExternalTest, UniquePtrStringsTestInvalidExternalStringTest,
    UniquePtrStringsTestIsAsciiTest, UniquePtrStringsTestJSONStringifyWellFormedTest,
    UniquePtrStringsTestRegress1402187Test, UniquePtrStringsTestRegress609831Test,
    UniquePtrStringsTestReplaceInvalidUtf8Test, UniquePtrStringsTestSliceFromConsTest,
    UniquePtrStringsTestSliceFromExternalTest, UniquePtrStringsTestSliceFromSliceTest,
    UniquePtrStringsTestStringCharacterStreamEdgeCasesTest, UniquePtrStringsTestStringCharacterStreamRandomTest,
    UniquePtrStringsTestStringEqualsTest, UniquePtrStringsTestStringOOMNewStringFromOneByteTest,
    UniquePtrStringsTestStringOOMNewStringFromUtf8Test, UniquePtrStringsTestStringReplaceAtomTwoByteResultTest,
    UniquePtrStringsTestTraverseTest, UniquePtrStringsTestTrivialSliceTest, UniquePtrStringsTestUtf8ConversionPerfTest,
    UniquePtrStringsTestUtf8ConversionTest,
    UniquePtrStringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest,
    UniquePtrStringsUninitializedTestOneByteArrayJoinTest, allocator, make_unique,
};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseScriptOrigin, optional_2};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::bit_field::{BIT_FIELD_MASK_2, BIT_FIELD_SHIFT_2, BitFieldU32_2_30};
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, check_eq_4, check_ge, check_not_null, cmp_eq_impl, cmp_eq_impl_13,
    cmp_eq_impl_2, cmp_eq_impl_3, cmp_eq_impl_5, cmp_eq_impl_i32_2, cmp_eq_impl_i32_usize, cmp_eq_impl_tagged_tagged_2,
    cmp_eq_impl_usize, cmp_eq_impl_usize_2, cmp_gt_impl_rhs, unreachable, v8_fatal,
};
use crate::src::base::macros::{arraysize, arraysize_2};
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{ConstVector, one_byte_vector_with_length, vector_of_initializer_list, vector_of_with_size};
use crate::src::common::globals::{AllocationType, MAX_INT, NOT_FOUND};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::logging;
use crate::src::copies::base::logging::cmp_ne_impl_u32_2;
use crate::src::execution::isolate;
use crate::src::execution::messages::MessageFormatter;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::AlwaysAllocateScopeForTesting;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    HeapObject, is_cons_string, is_external_string_heap_object, is_internalized_string_heap_object,
    is_seq_one_byte_string, is_seq_string_heap_object, is_seq_two_byte_string, is_sliced_string_heap_object,
};
use crate::src::objects::name::{HashFieldType, Name};
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, ConsStringIterator, ExternalOneByteString, ExternalString, ExternalTwoByteString, SlicedString, String,
    StringCharacterStream, StringShape,
};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::tagged::Tagged;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::strings::string_hasher::StringHasher;
use crate::src::utils::allocation::{delete_array, delete_array_const, new_array, str_dup};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_i8;
use crate::test_::unittests::copies::lib::math::log10;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_context, get_type_id_test_with_platform_with_default_platform_mixin,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{
    StaticOneByteResource, WithContextMixinVtable, WithDefaultPlatformMixinVtable,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    ascii_to_two_byte_string, ascii_to_two_byte_string_u16, try_run_js,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// Adapted from http://en.wikipedia.org/wiki/Multiply-with-carry
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MyRandomNumberGenerator {
    pub q: [u32; MyRandomNumberGenerator::Q_SIZE as usize],
    pub c: u32,
    pub i: u32,
}

impl MyRandomNumberGenerator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { Self::init(this, 0x5688C73E); }

    #[inline]
    pub unsafe fn init(this: *mut Self, seed: u32) {
        (*this).c = 362436;
        (*this).i = Self::Q_SIZE - 1;
        (*this).q[0] = seed;
        (*this).q[1] = seed.wrapping_add(INIT_PHI);
        (*this).q[2] = seed.wrapping_add(INIT_PHI).wrapping_add(INIT_PHI);
        for j in 3..Self::Q_SIZE {
            *(&raw mut (*this).q as *mut u32).offset(j as isize) = *(&raw mut (*this).q as *mut u32)
                .offset((j - 3) as isize)
                ^ *(&raw mut (*this).q as *mut u32).offset((j - 2) as isize)
                ^ INIT_PHI
                ^ j;
        }
    }
}

pub const INIT_PHI: u32 = 0x9E3779B9;

impl MyRandomNumberGenerator {
    #[inline]
    pub unsafe fn next(this: *mut Self) -> u32 {
        let a: usize = 18782;
        let r: u32 = 0xFFFFFFFE;
        (*this).i = (*this).i.wrapping_add(1) & (Self::Q_SIZE - 1);
        let t = a * *(&raw mut (*this).q as *mut u32).offset((*this).i as isize) as usize + (*this).c as usize;
        (*this).c = (t >> 32) as u32;
        let mut x = (t as u32).wrapping_add((*this).c);
        if x < (*this).c {
            x += 1;
            (*this).c = (*this).c.wrapping_add(1);
        }
        let p = (&raw mut (*this).q as *mut u32).offset((*this).i as isize);
        *p = r.wrapping_sub(x);
        *p
    }

    #[inline]
    pub unsafe fn next_with_max(this: *mut Self, max: i32) -> u32 { rt::rem(Self::next(this), max as u32) }

    #[inline]
    pub unsafe fn next_with_threshold(this: *mut Self, threshold: f64) -> bool {
        check!(threshold >= 0.0 && threshold <= 1.0, c"threshold >= 0.0 && threshold <= 1.0");
        if threshold == 1.0 {
            return true;
        }
        if threshold == 0.0 {
            return false;
        }
        let value = Self::next(this) % 100000;
        threshold > value as f64 / 100000.0
    }

    pub const Q_SIZE: u32 = 4096;
}

pub const DEEP_DEPTH: i32 = 8 * 1024;

pub const SUPER_DEEP_DEPTH: i32 = 80 * 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Resource {
    pub base: ExternalStringResource,
    pub data: *const u16,
    pub length: usize,
}

impl Resource {
    #[inline]
    pub unsafe fn new(data: *const u16, length: usize) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), data, length };
        this.base.base.vptr = &raw const RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        delete_array_const::<u16>((*this).data);
        ExternalStringResource::destroy(this as *mut ExternalStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceVtable {
    pub destroy: unsafe fn(*mut Resource),
    pub delete: unsafe fn(*mut Resource),
    pub is_cacheable: unsafe fn(*const Resource) -> bool,
    pub unaccount: unsafe fn(*mut Resource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const Resource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const Resource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut Resource),
    pub lock: unsafe fn(*const Resource),
    pub unlock: unsafe fn(*const Resource),
    pub data: unsafe fn(*const Resource) -> *const u16,
    pub length: unsafe fn(*const Resource) -> usize,
}

pub static RESOURCE_VTABLE: rt::Const<(rt::VTable<ResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ResourceVtable {
        destroy: Resource::destroy,
        delete: |p0| unsafe {
            Resource::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_cacheable: |p0| unsafe { ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase) },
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
        data: Resource::data,
        length: Resource::length,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: *const i8,
    pub length: usize,
}

impl OneByteResource {
    #[inline]
    pub unsafe fn new(data: *const i8, length: usize) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data, length };
        this.base.base.vptr = &raw const ONE_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ONE_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        delete_array_const::<i8>((*this).data);
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteResourceVtable {
    pub destroy: unsafe fn(*mut OneByteResource),
    pub delete: unsafe fn(*mut OneByteResource),
    pub is_cacheable: unsafe fn(*const OneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut OneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const OneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const OneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut OneByteResource),
    pub lock: unsafe fn(*const OneByteResource),
    pub unlock: unsafe fn(*const OneByteResource),
    pub data: unsafe fn(*const OneByteResource) -> *const i8,
    pub length: unsafe fn(*const OneByteResource) -> usize,
}

pub static ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<OneByteResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OneByteResourceVtable {
        destroy: OneByteResource::destroy,
        delete: |p0| unsafe {
            OneByteResource::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_cacheable: |p0| unsafe { ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase) },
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
        data: OneByteResource::data,
        length: OneByteResource::length,
    },
},));

pub unsafe fn initialize_building_blocks(
    isolate: *mut isolate::Isolate,
    building_blocks: *mut Handle<String>,
    bb_length: i32,
    long_blocks: bool,
    rng: *mut MyRandomNumberGenerator,
) {
    // A list of pointers that we don't have any interest in cleaning up.
    // If they are reachable from a root then leak detection won't complain.
    let factory = isolate::Isolate::factory(isolate);
    let v8_isolate = isolate as *mut Isolate;
    for i in 0..bb_length {
        let mut len = MyRandomNumberGenerator::next_with_max(rng, 16);
        let mut slice_head_chars: u32 = 0;
        let mut slice_tail_chars: u32 = 0;
        let mut slice_depth: u32 = 0;
        for _ in 0..3i32 {
            if MyRandomNumberGenerator::next_with_threshold(rng, 0.35) {
                slice_depth = slice_depth.wrapping_add(1);
            }
        }
        // Must truncate something for a slice string. Loop until
        // at least one end will be sliced.
        while slice_head_chars == 0 && slice_tail_chars == 0 {
            slice_head_chars = MyRandomNumberGenerator::next_with_max(rng, 15);
            slice_tail_chars = MyRandomNumberGenerator::next_with_max(rng, 12);
        }
        if long_blocks {
            // Generate building blocks which will never be merged
            len = len.wrapping_add(ConsString::MIN_LENGTH + 1);
        } else if len > 14 {
            len = len.wrapping_add(1234);
        }
        // Don't slice 0 length strings.
        if len == 0 {
            slice_depth = 0;
        }
        let slice_length = slice_depth.wrapping_mul(slice_head_chars.wrapping_add(slice_tail_chars));
        len = len.wrapping_add(slice_length);
        match MyRandomNumberGenerator::next_with_max(rng, 4) {
            0 => {
                rt::local!(buf, [u16; 2000]);
                for j in 0..len {
                    *(buf as *mut u16).offset(j as isize) = MyRandomNumberGenerator::next_with_max(rng, 0x10000) as u16;
                }
                *building_blocks.offset(i as isize) = Factory::new_string_from_two_byte(
                    factory,
                    ConstVector::<u16>::with_data(buf as *const u16, len as usize),
                    AllocationType::Young,
                )
                .to_handle_checked();
                for j in 0..len {
                    let _cmp = cmp_eq_impl(
                        *(buf as *mut u16).offset(j as isize),
                        String::get((*building_blocks.offset(i as isize)).arrow().arrow(), j),
                    );
                    rt::check!(_cmp, v8_fatal, c"buf[j] == building_blocks[i]->Get(j)");
                }
            }
            1 => {
                rt::local!(buf, [i8; 2000]);
                for j in 0..len {
                    *(buf as *mut i8).offset(j as isize) = MyRandomNumberGenerator::next_with_max(rng, 0x80) as i8;
                }
                *building_blocks.offset(i as isize) = FactoryBase::<Factory>::new_string_from_one_byte(
                    factory as *mut FactoryBase<Factory>,
                    one_byte_vector_with_length(buf as *const i8, len as usize),
                    AllocationType::Young,
                )
                .to_handle_checked();
                for j in 0..len {
                    let _cmp = cmp_eq_impl_i8(
                        *(buf as *mut i8).offset(j as isize),
                        String::get((*building_blocks.offset(i as isize)).arrow().arrow(), j),
                    );
                    rt::check!(_cmp, v8_fatal, c"buf[j] == building_blocks[i]->Get(j)");
                }
            }
            2 => {
                let buf = new_array::<u16>(len as usize);
                for j in 0..len {
                    *buf.offset(j as isize) = MyRandomNumberGenerator::next_with_max(rng, 0x10000) as u16;
                }
                let resource = rt::new_at(
                    rt::operator_new(size_of::<Resource>()) as *mut Resource,
                    Resource::new(buf, len as usize),
                );
                *building_blocks.offset(i as isize) = Utils::open_handle_ptr(Local::<v8_primitive::String>::deref(
                    &MaybeLocal::<v8_primitive::String>::to_local_checked(
                        &mut v8_primitive::String::new_external_two_byte(
                            v8_isolate,
                            resource as *mut ExternalStringResource,
                        ),
                    ),
                ));
                for j in 0..len {
                    let _cmp = cmp_eq_impl(
                        *buf.offset(j as isize),
                        String::get((*building_blocks.offset(i as isize)).arrow().arrow(), j),
                    );
                    rt::check!(_cmp, v8_fatal, c"buf[j] == building_blocks[i]->Get(j)");
                }
            }
            3 => {
                let buf = new_array::<i8>(len as usize);
                for j in 0..len {
                    *buf.offset(j as isize) = MyRandomNumberGenerator::next_with_max(rng, 0x80) as i8;
                }
                let resource = rt::new_at(
                    rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
                    OneByteResource::new(buf, len as usize),
                );
                *building_blocks.offset(i as isize) = Utils::open_handle_ptr(Local::<v8_primitive::String>::deref(
                    &MaybeLocal::<v8_primitive::String>::to_local_checked(
                        &mut v8_primitive::String::new_external_one_byte(
                            v8_isolate,
                            resource as *mut ExternalOneByteStringResource,
                        ),
                    ),
                ));
                for j in 0..len {
                    let _cmp = cmp_eq_impl_i8(
                        *buf.offset(j as isize),
                        String::get((*building_blocks.offset(i as isize)).arrow().arrow(), j),
                    );
                    rt::check!(_cmp, v8_fatal, c"buf[j] == building_blocks[i]->Get(j)");
                }
            }
            _ => {}
        }
        let mut j = slice_depth as i32;
        while j > 0 {
            *building_blocks.offset(i as isize) = Factory::new_sub_string_handle(
                factory,
                *building_blocks.offset(i as isize),
                slice_head_chars,
                String::length((*building_blocks.offset(i as isize)).arrow().arrow()).wrapping_sub(slice_tail_chars),
            );
            j -= 1;
        }
        check!(
            len == String::length((*building_blocks.offset(i as isize)).arrow().arrow()).wrapping_add(slice_length),
            c"len == building_blocks[i]->length() + slice_length"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsStringStats {
    pub leaves: i32,
    pub empty_leaves: i32,
    pub chars: i32,
    pub left_traversals: i32,
    pub right_traversals: i32,
}

impl ConsStringStats {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { Self::reset(this); }

    pub unsafe fn reset(this: *mut Self) {
        (*this).leaves = 0;
        (*this).empty_leaves = 0;
        (*this).chars = 0;
        (*this).left_traversals = 0;
        (*this).right_traversals = 0;
    }

    pub unsafe fn verify_equal(this: *const Self, that: *const Self) {
        check_eq!((*this).leaves, (*that).leaves, c"this->leaves_ == that.leaves_");
        check_eq!((*this).empty_leaves, (*that).empty_leaves, c"this->empty_leaves_ == that.empty_leaves_");
        check_eq!((*this).chars, (*that).chars, c"this->chars_ == that.chars_");
        check_eq!((*this).left_traversals, (*that).left_traversals, c"this->left_traversals_ == that.left_traversals_");
        check_eq!(
            (*this).right_traversals,
            (*that).right_traversals,
            c"this->right_traversals_ == that.right_traversals_"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsStringGenerationData {
    pub isolate: *mut isolate::Isolate,
    /// Input variables.
    pub early_termination_threshold: f64,
    pub leftness: f64,
    pub rightness: f64,
    pub empty_leaf_threshold: f64,
    pub max_leaves: i32,
    /// Cached data.
    pub building_blocks: [Handle<String>; ConsStringGenerationData::NUMBER_OF_BUILDING_BLOCKS as usize],
    pub empty_string: Tagged<String>,
    pub rng: MyRandomNumberGenerator,
    /// Stats.
    pub stats: ConsStringStats,
    pub early_terminations: i32,
}

impl ConsStringGenerationData {
    pub const NUMBER_OF_BUILDING_BLOCKS: i32 = 256;

    pub unsafe fn construct(this: *mut Self, isolate: *mut isolate::Isolate, long_blocks: bool) {
        (*this).isolate = isolate;
        rt::construct_array(
            &raw mut (*this).building_blocks as *mut Handle<String>,
            rt::len(&raw const (*this).building_blocks),
            |e_1| *e_1 = Handle::<String>::new(),
        );
        (*this).empty_string = <Tagged<String>>::new();
        MyRandomNumberGenerator::construct(&raw mut (*this).rng);
        ConsStringStats::construct(&raw mut (*this).stats);
        MyRandomNumberGenerator::init(&raw mut (*this).rng, 0x5688C73E);
        initialize_building_blocks(
            (*this).isolate,
            &raw mut (*this).building_blocks as *mut Handle<String>,
            Self::NUMBER_OF_BUILDING_BLOCKS,
            long_blocks,
            &raw mut (*this).rng,
        );
        <Tagged<String>>::assign_internalized_string(
            &raw mut (*this).empty_string,
            ReadOnlyRoots::from_isolate((*this).isolate).empty_string(),
        );
        Self::reset(this);
    }

    #[inline]
    pub unsafe fn block(this: *mut Self, offset: u32) -> Handle<String> {
        *(&raw mut (*this).building_blocks as *mut Handle<String>)
            .offset((offset % Self::NUMBER_OF_BUILDING_BLOCKS as u32) as isize)
    }

    #[inline]
    pub unsafe fn block_i32(this: *mut Self, offset: i32) -> Handle<String> {
        check_ge!(offset, 0, c"offset >= 0");
        *(&raw mut (*this).building_blocks as *mut Handle<String>)
            .offset((offset % Self::NUMBER_OF_BUILDING_BLOCKS) as isize)
    }

    pub unsafe fn reset(this: *mut Self) {
        (*this).early_termination_threshold = 0.01;
        (*this).leftness = 0.75;
        (*this).rightness = 0.75;
        (*this).empty_leaf_threshold = 0.02;
        (*this).max_leaves = 1000;
        ConsStringStats::reset(&raw mut (*this).stats);
        (*this).early_terminations = 0;
        MyRandomNumberGenerator::init(&raw mut (*this).rng, 0x5688C73E);
    }
}

pub unsafe fn accumulate_stats(cons_string: Tagged<ConsString>, stats: *mut ConsStringStats) {
    let left_length = String::length(ConsString::first(cons_string.arrow()).arrow());
    let right_length = String::length(ConsString::second(cons_string.arrow()).arrow());
    check!(
        String::length(cons_string.arrow() as *const String) == left_length.wrapping_add(right_length),
        c"cons_string->length() == left_length + right_length"
    );
    // Check left side.
    let left_is_cons = is_cons_string(ConsString::first(cons_string.arrow()).base);
    if left_is_cons {
        (*stats).left_traversals = (*stats).left_traversals.wrapping_add(1);
        accumulate_stats(
            cast::<Tagged<String>, Tagged<ConsString>, ConsString, String>(ConsString::first(cons_string.arrow())),
            stats,
        );
    } else {
        let _cmp = cmp_ne_impl_u32_2(left_length, 0);
        rt::check!(_cmp, v8_fatal, c"left_length != 0");
        (*stats).leaves = (*stats).leaves.wrapping_add(1);
        (*stats).chars = (*stats).chars.wrapping_add(left_length as i32);
    }
    // Check right side.
    if is_cons_string(ConsString::second(cons_string.arrow()).base) {
        (*stats).right_traversals = (*stats).right_traversals.wrapping_add(1);
        accumulate_stats(
            cast::<Tagged<String>, Tagged<ConsString>, ConsString, String>(ConsString::second(cons_string.arrow())),
            stats,
        );
    } else {
        if right_length == 0 {
            (*stats).empty_leaves = (*stats).empty_leaves.wrapping_add(1);
            check!(!left_is_cons, c"!left_is_cons");
        }
        (*stats).leaves = (*stats).leaves.wrapping_add(1);
        (*stats).chars = (*stats).chars.wrapping_add(right_length as i32);
    }
}

pub unsafe fn accumulate_stats_string(cons_string: DirectHandle<String>, stats: *mut ConsStringStats) {
    if is_cons_string(cons_string.deref().base) {
        accumulate_stats(cast::<Tagged<String>, Tagged<ConsString>, ConsString, String>(cons_string.deref()), stats);
        return;
    }
    // This string got flattened by gc.
    (*stats).chars = (*stats).chars.wrapping_add(String::length(cons_string.arrow().arrow().arrow()) as i32);
}

pub unsafe fn accumulate_stats_with_operator(cons_string: Tagged<ConsString>, stats: *mut ConsStringStats) {
    rt::local!(iter = ConsStringIterator::construct_with_cons_string(cons_string, 0));
    let mut offset: u32 = 0;
    let mut string = ConsStringIterator::next(iter, &raw mut offset);
    while !string.base.is_null() {
        // Accumulate stats.
        let _cmp = cmp_eq_impl_i32_2(0, offset);
        rt::check!(_cmp, v8_fatal, c"0 == offset");
        (*stats).leaves = (*stats).leaves.wrapping_add(1);
        (*stats).chars = (*stats).chars.wrapping_add(String::length(string.arrow()) as i32);
        string = ConsStringIterator::next(iter, &raw mut offset);
    }
}

pub unsafe fn verify_cons_string(root: DirectHandle<String>, data: *mut ConsStringGenerationData) {
    // Verify basic data.
    check!(is_cons_string(root.deref().base), c"IsConsString(*root)");
    let _cmp = cmp_eq_impl_13::<u32, i32>(String::length(root.arrow().arrow().arrow()), (*data).stats.chars);
    rt::check!(_cmp, v8_fatal, c"root->length() == data->stats_.chars_");
    // Recursive verify.
    rt::local!(stats = ConsStringStats::construct());
    accumulate_stats(cast::<Tagged<String>, Tagged<ConsString>, ConsString, String>(root.deref()), stats);
    ConsStringStats::verify_equal(stats, &raw const (*data).stats);
    // Iteratively verify.
    ConsStringStats::reset(stats);
    accumulate_stats_with_operator(cast::<Tagged<String>, Tagged<ConsString>, ConsString, String>(root.deref()), stats);
    // Don't see these. Must copy over.
    (*stats).empty_leaves = (*data).stats.empty_leaves;
    (*stats).left_traversals = (*data).stats.left_traversals;
    (*stats).right_traversals = (*data).stats.right_traversals;
    // Adjust total leaves to compensate.
    (*stats).leaves = (*stats).leaves.wrapping_add((*stats).empty_leaves);
    ConsStringStats::verify_equal(stats, &raw const (*data).stats);
}

pub unsafe fn construct_random_string(data: *mut ConsStringGenerationData, max_recursion: u32) -> Handle<String> {
    let isolate = (*data).isolate;
    let factory = isolate::Isolate::factory(isolate);
    // Compute termination characteristics.
    let mut terminate = false;
    let flat = MyRandomNumberGenerator::next_with_threshold(&raw mut (*data).rng, (*data).empty_leaf_threshold);
    let terminate_early =
        MyRandomNumberGenerator::next_with_threshold(&raw mut (*data).rng, (*data).early_termination_threshold);
    if terminate_early {
        (*data).early_terminations = (*data).early_terminations.wrapping_add(1);
    }
    // The obvious condition.
    terminate |= max_recursion == 0;
    // Flat cons string terminate by definition.
    terminate |= flat;
    // Cap for max leaves.
    terminate |= (*data).stats.leaves >= (*data).max_leaves;
    // Roll the dice.
    terminate |= terminate_early;
    // Compute termination characteristics for each side.
    let terminate_left =
        terminate || !MyRandomNumberGenerator::next_with_threshold(&raw mut (*data).rng, (*data).leftness);
    let terminate_right =
        terminate || !MyRandomNumberGenerator::next_with_threshold(&raw mut (*data).rng, (*data).rightness);
    // Generate left string.
    let mut left = Handle::<String>::new();
    if terminate_left {
        left = ConsStringGenerationData::block(data, MyRandomNumberGenerator::next(&raw mut (*data).rng));
        (*data).stats.leaves = (*data).stats.leaves.wrapping_add(1);
        (*data).stats.chars = (*data).stats.chars.wrapping_add(String::length(left.arrow().arrow()) as i32);
    } else {
        (*data).stats.left_traversals = (*data).stats.left_traversals.wrapping_add(1);
    }
    // Generate right string.
    let mut right = Handle::<String>::new();
    if terminate_right {
        right = ConsStringGenerationData::block(data, MyRandomNumberGenerator::next(&raw mut (*data).rng));
        (*data).stats.leaves = (*data).stats.leaves.wrapping_add(1);
        (*data).stats.chars = (*data).stats.chars.wrapping_add(String::length(right.arrow().arrow()) as i32);
    } else {
        (*data).stats.right_traversals = (*data).stats.right_traversals.wrapping_add(1);
    }
    // Generate the necessary sub-nodes recursively.
    if !terminate_right {
        // Need to balance generation fairly.
        if !terminate_left && MyRandomNumberGenerator::next_with_threshold(&raw mut (*data).rng, 0.5) {
            left = construct_random_string(data, max_recursion.wrapping_sub(1));
        }
        right = construct_random_string(data, max_recursion.wrapping_sub(1));
    }
    if !terminate_left && left.base.is_null() {
        left = construct_random_string(data, max_recursion.wrapping_sub(1));
    }
    // Build the cons string.
    let root = FactoryBase::<Factory>::new_cons_string_left_handle(
        factory as *mut FactoryBase<Factory>,
        left,
        right,
        AllocationType::Young,
    )
    .to_handle_checked();
    check!(
        is_cons_string(root.deref().base) && !String::is_flat(root.arrow().arrow()),
        c"IsConsString(*root) && !root->IsFlat()"
    );
    // Special work needed for flat string.
    if flat {
        (*data).stats.empty_leaves = (*data).stats.empty_leaves.wrapping_add(1);
        String::flatten_isolate_string_handle(isolate, root, AllocationType::Young);
        check!(
            is_cons_string(root.deref().base) && String::is_flat(root.arrow().arrow()),
            c"IsConsString(*root) && root->IsFlat()"
        );
    }
    root
}

pub unsafe fn construct_left(data: *mut ConsStringGenerationData, depth: i32) -> Handle<String> {
    let factory = isolate::Isolate::factory((*data).isolate);
    let mut answer = Factory::new_string_from_static_chars::<1>(
        factory,
        rt::EMPTY.as_ptr() as *const [i8; 1],
        AllocationType::Young,
    );
    (*data).stats.leaves = (*data).stats.leaves.wrapping_add(1);
    for i in 0..depth {
        let block = ConsStringGenerationData::block_i32(data, i);
        let next = FactoryBase::<Factory>::new_cons_string_left_handle(
            factory as *mut FactoryBase<Factory>,
            answer,
            block,
            AllocationType::Young,
        )
        .to_handle_checked();
        if is_cons_string(next.deref().base) {
            (*data).stats.leaves = (*data).stats.leaves.wrapping_add(1);
        }
        (*data).stats.chars = (*data).stats.chars.wrapping_add(String::length(block.arrow().arrow()) as i32);
        answer = next;
    }
    (*data).stats.left_traversals = (*data).stats.leaves.wrapping_sub(2);
    answer
}

pub unsafe fn construct_right(data: *mut ConsStringGenerationData, depth: i32) -> Handle<String> {
    let factory = isolate::Isolate::factory((*data).isolate);
    let mut answer = Factory::new_string_from_static_chars::<1>(
        factory,
        rt::EMPTY.as_ptr() as *const [i8; 1],
        AllocationType::Young,
    );
    (*data).stats.leaves = (*data).stats.leaves.wrapping_add(1);
    let mut i = depth.wrapping_sub(1);
    while i >= 0 {
        let block = ConsStringGenerationData::block_i32(data, i);
        let next = FactoryBase::<Factory>::new_cons_string_left_handle(
            factory as *mut FactoryBase<Factory>,
            block,
            answer,
            AllocationType::Young,
        )
        .to_handle_checked();
        if is_cons_string(next.deref().base) {
            (*data).stats.leaves = (*data).stats.leaves.wrapping_add(1);
        }
        (*data).stats.chars = (*data).stats.chars.wrapping_add(String::length(block.arrow().arrow()) as i32);
        answer = next;
        i -= 1;
    }
    (*data).stats.right_traversals = (*data).stats.leaves.wrapping_sub(2);
    answer
}

pub unsafe fn construct_balanced_helper(data: *mut ConsStringGenerationData, from: i32, to: i32) -> Handle<String> {
    let factory = isolate::Isolate::factory((*data).isolate);
    check!(to > from, c"to > from");
    if to.wrapping_sub(from) == 1 {
        (*data).stats.chars = (*data)
            .stats
            .chars
            .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, from).arrow().arrow()) as i32);
        return ConsStringGenerationData::block_i32(data, from);
    }
    if to.wrapping_sub(from) == 2 {
        (*data).stats.chars = (*data)
            .stats
            .chars
            .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, from).arrow().arrow()) as i32);
        (*data).stats.chars = (*data)
            .stats
            .chars
            .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, from + 1).arrow().arrow()) as i32);
        return FactoryBase::<Factory>::new_cons_string_left_handle(
            factory as *mut FactoryBase<Factory>,
            ConsStringGenerationData::block_i32(data, from),
            ConsStringGenerationData::block_i32(data, from + 1),
            AllocationType::Young,
        )
        .to_handle_checked();
    }
    let part1 = construct_balanced_helper(data, from, from.wrapping_add(to.wrapping_sub(from) / 2));
    let part2 = construct_balanced_helper(data, from.wrapping_add(to.wrapping_sub(from) / 2), to);
    if is_cons_string(part1.deref().base) {
        (*data).stats.left_traversals = (*data).stats.left_traversals.wrapping_add(1);
    }
    if is_cons_string(part2.deref().base) {
        (*data).stats.right_traversals = (*data).stats.right_traversals.wrapping_add(1);
    }
    FactoryBase::<Factory>::new_cons_string_left_handle(
        factory as *mut FactoryBase<Factory>,
        part1,
        part2,
        AllocationType::Young,
    )
    .to_handle_checked()
}

pub unsafe fn construct_balanced(data: *mut ConsStringGenerationData, depth: i32) -> Handle<String> {
    let string = construct_balanced_helper(data, 0, depth);
    (*data).stats.leaves = (*data).stats.left_traversals.wrapping_add((*data).stats.right_traversals).wrapping_add(2);
    string
}

pub unsafe fn traverse(s1: DirectHandle<String>, s2: DirectHandle<String>) {
    let mut i: i32 = 0;
    rt::object!(character_stream_1 = StringCharacterStream::construct(s1.deref(), 0));
    rt::object!(character_stream_2 = StringCharacterStream::construct(s2.deref(), 0));
    while StringCharacterStream::has_more(character_stream_1) {
        check!(StringCharacterStream::has_more(character_stream_2), c"character_stream_2.HasMore()");
        let c = StringCharacterStream::get_next(character_stream_1);
        let _cmp = cmp_eq_impl(c, StringCharacterStream::get_next(character_stream_2));
        rt::check!(_cmp, v8_fatal, c"c == character_stream_2.GetNext()");
        i = i.wrapping_add(1);
    }
    check!(!StringCharacterStream::has_more(character_stream_1), c"!character_stream_1.HasMore()");
    check!(!StringCharacterStream::has_more(character_stream_2), c"!character_stream_2.HasMore()");
    let _cmp = cmp_eq_impl_13::<u32, i32>(String::length(s1.arrow().arrow().arrow()), i);
    rt::check!(_cmp, v8_fatal, c"s1->length() == i");
    let _cmp = cmp_eq_impl_13::<u32, i32>(String::length(s2.arrow().arrow().arrow()), i);
    rt::check!(_cmp, v8_fatal, c"s2->length() == i");
}

pub unsafe fn traverse_first(s1: DirectHandle<String>, s2: DirectHandle<String>, chars: i32) {
    let mut i: i32 = 0;
    rt::object!(character_stream_1 = StringCharacterStream::construct(s1.deref(), 0));
    rt::object!(character_stream_2 = StringCharacterStream::construct(s2.deref(), 0));
    while StringCharacterStream::has_more(character_stream_1) && i < chars {
        check!(StringCharacterStream::has_more(character_stream_2), c"character_stream_2.HasMore()");
        let c = StringCharacterStream::get_next(character_stream_1);
        let _cmp = cmp_eq_impl(c, StringCharacterStream::get_next(character_stream_2));
        rt::check!(_cmp, v8_fatal, c"c == character_stream_2.GetNext()");
        i += 1;
    }
    String::get(s1.arrow().arrow().arrow(), String::length(s1.arrow().arrow().arrow()).wrapping_sub(1));
    String::get(s2.arrow().arrow().arrow(), String::length(s2.arrow().arrow().arrow()).wrapping_sub(1));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestTraverseTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestTraverseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::printf(c"TestTraverse\n".as_ptr(), rt::va!());
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        rt::local!(data = ConsStringGenerationData::construct(isolate, false));
        let flat = construct_balanced(data, DEEP_DEPTH);
        String::flatten_isolate_string_handle(isolate, flat, AllocationType::Young);
        let left_asymmetric = construct_left(data, DEEP_DEPTH);
        let right_asymmetric = construct_right(data, DEEP_DEPTH);
        let symmetric = construct_balanced(data, DEEP_DEPTH);
        rt::printf(c"1\n".as_ptr(), rt::va!());
        traverse(DirectHandle::<String>::from_handle(flat), DirectHandle::<String>::from_handle(symmetric));
        rt::printf(c"2\n".as_ptr(), rt::va!());
        traverse(DirectHandle::<String>::from_handle(flat), DirectHandle::<String>::from_handle(left_asymmetric));
        rt::printf(c"3\n".as_ptr(), rt::va!());
        traverse(DirectHandle::<String>::from_handle(flat), DirectHandle::<String>::from_handle(right_asymmetric));
        rt::printf(c"4\n".as_ptr(), rt::va!());
        let left_deep_asymmetric = construct_left(data, SUPER_DEEP_DEPTH);
        let right_deep_asymmetric = DirectHandle::<String>::from_handle(construct_right(data, SUPER_DEEP_DEPTH));
        rt::printf(c"5\n".as_ptr(), rt::va!());
        traverse_first(
            DirectHandle::<String>::from_handle(left_asymmetric),
            DirectHandle::<String>::from_handle(left_deep_asymmetric),
            1050,
        );
        rt::printf(c"6\n".as_ptr(), rt::va!());
        traverse_first(DirectHandle::<String>::from_handle(left_asymmetric), right_deep_asymmetric, 65536);
        rt::printf(c"7\n".as_ptr(), rt::va!());
        String::flatten_isolate_string_handle(isolate, left_asymmetric, AllocationType::Young);
        rt::printf(c"10\n".as_ptr(), rt::va!());
        traverse(DirectHandle::<String>::from_handle(flat), DirectHandle::<String>::from_handle(left_asymmetric));
        rt::printf(c"11\n".as_ptr(), rt::va!());
        String::flatten_isolate_string_handle(isolate, right_asymmetric, AllocationType::Young);
        rt::printf(c"12\n".as_ptr(), rt::va!());
        traverse(DirectHandle::<String>::from_handle(flat), DirectHandle::<String>::from_handle(right_asymmetric));
        rt::printf(c"14\n".as_ptr(), rt::va!());
        String::flatten_isolate_string_handle(isolate, symmetric, AllocationType::Young);
        rt::printf(c"15\n".as_ptr(), rt::va!());
        traverse(DirectHandle::<String>::from_handle(flat), DirectHandle::<String>::from_handle(symmetric));
        rt::printf(c"16\n".as_ptr(), rt::va!());
        String::flatten_isolate_string_handle(isolate, left_deep_asymmetric, AllocationType::Young);
        rt::printf(c"18\n".as_ptr(), rt::va!());
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestTraverseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Traverse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    569,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                569,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                569,
            ),
            UniquePtrStringsTestTraverseTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<StringsTestTraverseTest>>(TestFactoryImplVtable::<
                        StringsTestTraverseTest,
                    >::new_strings_test_traverse_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestTraverseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const STRINGS_TEST_TRAVERSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestTraverseTestVtable {
    pub destroy: unsafe fn(*mut StringsTestTraverseTest),
    pub delete: unsafe fn(*mut StringsTestTraverseTest),
    pub set_up: unsafe fn(*mut StringsTestTraverseTest),
    pub tear_down: unsafe fn(*mut StringsTestTraverseTest),
    pub test_body: unsafe fn(*mut StringsTestTraverseTest),
    pub setup: unsafe fn(*mut StringsTestTraverseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_TRAVERSE_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestTraverseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTestTraverseTestVtable {
            destroy: StringsTestTraverseTest::destroy,
            delete: |p0| unsafe {
                StringsTestTraverseTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringsTestTraverseTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestConsStringWithEmptyFirstFlattenTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestConsStringWithEmptyFirstFlattenTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::printf(c"ConsStringWithEmptyFirstFlatten\n".as_ptr(), rt::va!());
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let initial_fst = FactoryBase::<Factory>::new_string_from_ascii_checked(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"fst012345".as_ptr(),
            AllocationType::Young,
        );
        let initial_snd = FactoryBase::<Factory>::new_string_from_ascii_checked(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"snd012345".as_ptr(),
            AllocationType::Young,
        );
        let str_ = FactoryBase::<Factory>::new_cons_string_left_handle(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            initial_fst,
            initial_snd,
            AllocationType::Young,
        )
        .to_handle_checked();
        check!(is_cons_string(str_.deref().base), c"IsConsString(*str)");
        let cons = cast::<Handle<String>, Handle<ConsString>, ConsString, String>(str_);
        let initial_length = String::length(cons.arrow().arrow() as *const String) as i32;
        // set_first / set_second does not update the length (which the heap verifier
        // checks), so we need to ensure the length stays the same.

        let new_fst = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        let new_snd = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"snd012345012345678".as_ptr(),
            AllocationType::Young,
        ));
        ConsString::set_first(cons.arrow().arrow(), new_fst.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        ConsString::set_second(cons.arrow().arrow(), new_snd.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        check!(!ConsString::is_flat(cons.arrow().arrow()), c"!cons->IsFlat()");
        let _cmp = cmp_eq_impl_i32_2(
            initial_length,
            String::length(new_fst.arrow().arrow().arrow())
                .wrapping_add(String::length(new_snd.arrow().arrow().arrow())),
        );
        rt::check!(_cmp, v8_fatal, c"initial_length == new_fst->length() + new_snd->length()");
        let _cmp = cmp_eq_impl_i32_2(initial_length, String::length(cons.arrow().arrow() as *const String));
        rt::check!(_cmp, v8_fatal, c"initial_length == cons->length()");
        // Make sure Flatten doesn't alloc a new string.
        let flat = DirectHandle::<String>::from_handle(String::flatten_isolate_cons_string_handle(
            isolate,
            cons,
            AllocationType::Young,
        ));
        check!(String::is_flat(flat.arrow().arrow().arrow()), c"flat->IsFlat()");
        let _cmp = cmp_eq_impl_i32_2(initial_length, String::length(flat.arrow().arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"initial_length == flat->length()");
    }
}

pub static STRINGS_TEST_CONS_STRING_WITH_EMPTY_FIRST_FLATTEN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_cons_string_with_empty_first_flatten_test_test_info() {
    *STRINGS_TEST_CONS_STRING_WITH_EMPTY_FIRST_FLATTEN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestConsStringWithEmptyFirstFlattenTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConsStringWithEmptyFirstFlatten".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    610,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                610,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                610,
            ),
            UniquePtrStringsTestConsStringWithEmptyFirstFlattenTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestConsStringWithEmptyFirstFlattenTest>>(TestFactoryImplVtable::<StringsTestConsStringWithEmptyFirstFlattenTest>::new_strings_test_cons_string_with_empty_first_flatten_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestConsStringWithEmptyFirstFlattenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_CONS_STRING_WITH_EMPTY_FIRST_FLATTEN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestConsStringWithEmptyFirstFlattenTestVtable {
    pub destroy: unsafe fn(*mut StringsTestConsStringWithEmptyFirstFlattenTest),
    pub delete: unsafe fn(*mut StringsTestConsStringWithEmptyFirstFlattenTest),
    pub set_up: unsafe fn(*mut StringsTestConsStringWithEmptyFirstFlattenTest),
    pub tear_down: unsafe fn(*mut StringsTestConsStringWithEmptyFirstFlattenTest),
    pub test_body: unsafe fn(*mut StringsTestConsStringWithEmptyFirstFlattenTest),
    pub setup: unsafe fn(*mut StringsTestConsStringWithEmptyFirstFlattenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_CONS_STRING_WITH_EMPTY_FIRST_FLATTEN_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestConsStringWithEmptyFirstFlattenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestConsStringWithEmptyFirstFlattenTestVtable {
        destroy: StringsTestConsStringWithEmptyFirstFlattenTest::destroy,
        delete: |p0| unsafe {
            StringsTestConsStringWithEmptyFirstFlattenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestConsStringWithEmptyFirstFlattenTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn verify_character_stream(flat_string: Tagged<String>, cons_string: Tagged<String>) {
    // Do not want to test ConString traversal on flat string.
    check!(
        String::is_flat(flat_string.arrow()) && !is_cons_string(flat_string.base),
        c"flat_string->IsFlat() && !IsConsString(flat_string)"
    );
    check!(is_cons_string(cons_string.base), c"IsConsString(cons_string)");
    // TODO(dcarney) Test stream reset as well.
    let length = String::length(flat_string.arrow()) as i32;
    // Iterate start search in multiple places in the string.
    let outer_iterations: i32 = if length > 20 { 20 } else { length };
    let mut j: i32 = 0;
    while j <= outer_iterations {
        {
            let mut offset: i32 = rt::div(length.wrapping_mul(j), outer_iterations);
            if offset < 0 {
                offset = 0;
            }
            // Want to test the offset == length case.
            if offset > length {
                offset = length;
            }
            rt::object!(flat_stream = StringCharacterStream::construct(flat_string, offset as u32));
            rt::object!(cons_stream = StringCharacterStream::construct(cons_string, offset as u32));
            for i in offset..length {
                let c = String::get(flat_string.arrow(), i as u32);
                check!(StringCharacterStream::has_more(flat_stream), c"flat_stream.HasMore()");
                check!(StringCharacterStream::has_more(cons_stream), c"cons_stream.HasMore()");
                let _cmp = cmp_eq_impl(c, StringCharacterStream::get_next(flat_stream));
                rt::check!(_cmp, v8_fatal, c"c == flat_stream.GetNext()");
                let _cmp = cmp_eq_impl(c, StringCharacterStream::get_next(cons_stream));
                rt::check!(_cmp, v8_fatal, c"c == cons_stream.GetNext()");
            }
            check!(!StringCharacterStream::has_more(flat_stream), c"!flat_stream.HasMore()");
            check!(!StringCharacterStream::has_more(cons_stream), c"!cons_stream.HasMore()");
        }
        j = j.wrapping_add(1);
    }
}

pub unsafe fn test_string_character_stream(
    isolate: *mut isolate::Isolate,
    build: Option<unsafe fn(i32, *mut ConsStringGenerationData) -> DirectHandle<String>>,
    test_cases: i32,
) {
    rt::object!(gc_global = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).gc_global, true));
    let _outer_scope = rt::scoped(handles::HandleScope::new(isolate));
    rt::local!(data = ConsStringGenerationData::construct(isolate, true));
    for i in 0..test_cases {
        rt::printf(c"%d\n".as_ptr(), rt::va!(i));
        let _inner_scope = rt::scoped(handles::HandleScope::new(isolate));
        let _always_allocate = rt::scoped(AlwaysAllocateScopeForTesting::new(isolate::Isolate::heap(isolate)));
        // Build flat version of cons string.
        let flat_string: DirectHandle<String> = rt::known(build)(i, data);
        rt::local!(flat_string_stats = ConsStringStats::construct());
        accumulate_stats_string(flat_string, flat_string_stats);
        // Flatten string.
        String::flatten_isolate_string_direct_handle(isolate, flat_string, AllocationType::Young);
        // Build unflattened version of cons string to test.
        let cons_string: DirectHandle<String> = rt::known(build)(i, data);
        rt::local!(cons_string_stats = ConsStringStats::construct());
        accumulate_stats_string(cons_string, cons_string_stats);
        // Full verify of cons string.
        ConsStringStats::verify_equal(cons_string_stats, flat_string_stats);
        ConsStringStats::verify_equal(cons_string_stats, &raw const (*data).stats);
        verify_cons_string(cons_string, data);
        // TODO(leszeks): Remove Tagged cast when .first() returns a Tagged.
        let flat_string_ptr: Tagged<String> = if is_cons_string(flat_string.deref().base) {
            ConsString::first(
                cast::<Tagged<String>, Tagged<ConsString>, ConsString, String>(flat_string.deref()).arrow(),
            )
        } else {
            flat_string.deref()
        };
        verify_character_stream(flat_string_ptr, cons_string.deref());
    }
}

pub const CHARACTER_STREAM_NON_RANDOM_CASES: i32 = 8;

pub unsafe fn build_edge_case_cons_string(test_case: i32, data: *mut ConsStringGenerationData) -> DirectHandle<String> {
    let isolate = (*data).isolate;
    let factory = isolate::Isolate::factory(isolate);
    ConsStringGenerationData::reset(data);
    match test_case {
        0 => return DirectHandle::<String>::from_handle(construct_balanced(data, 71)),
        1 => return DirectHandle::<String>::from_handle(construct_left(data, 71)),
        2 => return DirectHandle::<String>::from_handle(construct_right(data, 71)),
        3 => return DirectHandle::<String>::from_handle(construct_left(data, 10)),
        4 => return DirectHandle::<String>::from_handle(construct_right(data, 10)),
        5 => {
            // 2 element balanced tree.
            (*data).stats.chars = (*data)
                .stats
                .chars
                .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, 0).arrow().arrow()) as i32);
            (*data).stats.chars = (*data)
                .stats
                .chars
                .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, 1).arrow().arrow()) as i32);
            (*data).stats.leaves = (*data).stats.leaves.wrapping_add(2);
            return DirectHandle::from_handle(
                FactoryBase::<Factory>::new_cons_string_left_handle(
                    factory as *mut FactoryBase<Factory>,
                    ConsStringGenerationData::block_i32(data, 0),
                    ConsStringGenerationData::block_i32(data, 1),
                    AllocationType::Young,
                )
                .to_handle_checked(),
            );
        }
        6 => {
            // Simple flattened tree.
            (*data).stats.chars = (*data)
                .stats
                .chars
                .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, 0).arrow().arrow()) as i32);
            (*data).stats.chars = (*data)
                .stats
                .chars
                .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, 1).arrow().arrow()) as i32);
            (*data).stats.leaves = (*data).stats.leaves.wrapping_add(2);
            (*data).stats.empty_leaves = (*data).stats.empty_leaves.wrapping_add(1);
            let string = FactoryBase::<Factory>::new_cons_string_left_handle(
                factory as *mut FactoryBase<Factory>,
                ConsStringGenerationData::block_i32(data, 0),
                ConsStringGenerationData::block_i32(data, 1),
                AllocationType::Young,
            )
            .to_handle_checked();
            String::flatten_isolate_string_handle(isolate, string, AllocationType::Young);
            return DirectHandle::from_handle(string);
        }
        7 => {
            // Left node flattened.
            (*data).stats.chars = (*data)
                .stats
                .chars
                .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, 0).arrow().arrow()) as i32);
            (*data).stats.chars = (*data)
                .stats
                .chars
                .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, 1).arrow().arrow()) as i32);
            (*data).stats.chars = (*data)
                .stats
                .chars
                .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, 2).arrow().arrow()) as i32);
            (*data).stats.leaves = (*data).stats.leaves.wrapping_add(3);
            (*data).stats.empty_leaves = (*data).stats.empty_leaves.wrapping_add(1);
            (*data).stats.left_traversals = (*data).stats.left_traversals.wrapping_add(1);
            let left = FactoryBase::<Factory>::new_cons_string_left_handle(
                factory as *mut FactoryBase<Factory>,
                ConsStringGenerationData::block_i32(data, 0),
                ConsStringGenerationData::block_i32(data, 1),
                AllocationType::Young,
            )
            .to_handle_checked();
            String::flatten_isolate_string_handle(isolate, left, AllocationType::Young);
            return DirectHandle::from_handle(
                FactoryBase::<Factory>::new_cons_string_left_handle(
                    factory as *mut FactoryBase<Factory>,
                    left,
                    ConsStringGenerationData::block_i32(data, 2),
                    AllocationType::Young,
                )
                .to_handle_checked(),
            );
        }
        8 => {
            // Left node and right node flattened.
            (*data).stats.chars = (*data)
                .stats
                .chars
                .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, 0).arrow().arrow()) as i32);
            (*data).stats.chars = (*data)
                .stats
                .chars
                .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, 1).arrow().arrow()) as i32);
            (*data).stats.chars = (*data)
                .stats
                .chars
                .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, 2).arrow().arrow()) as i32);
            (*data).stats.chars = (*data)
                .stats
                .chars
                .wrapping_add(String::length(ConsStringGenerationData::block_i32(data, 3).arrow().arrow()) as i32);
            (*data).stats.leaves = (*data).stats.leaves.wrapping_add(4);
            (*data).stats.empty_leaves = (*data).stats.empty_leaves.wrapping_add(2);
            (*data).stats.left_traversals = (*data).stats.left_traversals.wrapping_add(1);
            (*data).stats.right_traversals = (*data).stats.right_traversals.wrapping_add(1);
            let left = FactoryBase::<Factory>::new_cons_string_left_handle(
                factory as *mut FactoryBase<Factory>,
                ConsStringGenerationData::block_i32(data, 0),
                ConsStringGenerationData::block_i32(data, 1),
                AllocationType::Young,
            )
            .to_handle_checked();
            String::flatten_isolate_string_handle(isolate, left, AllocationType::Young);
            let right = FactoryBase::<Factory>::new_cons_string_left_handle(
                factory as *mut FactoryBase<Factory>,
                ConsStringGenerationData::block_i32(data, 2),
                ConsStringGenerationData::block_i32(data, 2),
                AllocationType::Young,
            )
            .to_handle_checked();
            String::flatten_isolate_string_handle(isolate, right, AllocationType::Young);
            return DirectHandle::from_handle(
                FactoryBase::<Factory>::new_cons_string_left_handle(
                    factory as *mut FactoryBase<Factory>,
                    left,
                    right,
                    AllocationType::Young,
                )
                .to_handle_checked(),
            );
        }
        _ => {}
    }
    unreachable!()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringCharacterStreamEdgeCasesTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestStringCharacterStreamEdgeCasesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::printf(c"TestStringCharacterStreamEdgeCases\n".as_ptr(), rt::va!());
        test_string_character_stream(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(build_edge_case_cons_string), CHARACTER_STREAM_NON_RANDOM_CASES);
    }
}

pub static STRINGS_TEST_STRING_CHARACTER_STREAM_EDGE_CASES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_string_character_stream_edge_cases_test_test_info() {
    *STRINGS_TEST_STRING_CHARACTER_STREAM_EDGE_CASES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestStringCharacterStreamEdgeCasesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringCharacterStreamEdgeCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    798,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                798,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                798,
            ),
            UniquePtrStringsTestStringCharacterStreamEdgeCasesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestStringCharacterStreamEdgeCasesTest>>(TestFactoryImplVtable::<StringsTestStringCharacterStreamEdgeCasesTest>::new_strings_test_string_character_stream_edge_cases_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestStringCharacterStreamEdgeCasesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_STRING_CHARACTER_STREAM_EDGE_CASES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringCharacterStreamEdgeCasesTestVtable {
    pub destroy: unsafe fn(*mut StringsTestStringCharacterStreamEdgeCasesTest),
    pub delete: unsafe fn(*mut StringsTestStringCharacterStreamEdgeCasesTest),
    pub set_up: unsafe fn(*mut StringsTestStringCharacterStreamEdgeCasesTest),
    pub tear_down: unsafe fn(*mut StringsTestStringCharacterStreamEdgeCasesTest),
    pub test_body: unsafe fn(*mut StringsTestStringCharacterStreamEdgeCasesTest),
    pub setup: unsafe fn(*mut StringsTestStringCharacterStreamEdgeCasesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_STRING_CHARACTER_STREAM_EDGE_CASES_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestStringCharacterStreamEdgeCasesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestStringCharacterStreamEdgeCasesTestVtable {
        destroy: StringsTestStringCharacterStreamEdgeCasesTest::destroy,
        delete: |p0| unsafe {
            StringsTestStringCharacterStreamEdgeCasesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestStringCharacterStreamEdgeCasesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub const BALANCES: i32 = 3;

pub const TREE_LENGTHS: i32 = 4;

pub const EMPTY_LEAVES: i32 = 4;

pub const UNIQUE_RANDOM_PARAMETERS: i32 = BALANCES * TREE_LENGTHS * EMPTY_LEAVES;

pub unsafe fn initialize_generation_data(mut test_case: i32, data: *mut ConsStringGenerationData) {
    // Clear the settings and reinit the rng.
    ConsStringGenerationData::reset(data);
    // Spin up the rng to a known location that is unique per test.
    for _ in 0..test_case.wrapping_mul(PER_TEST_JUMP) {
        MyRandomNumberGenerator::next(&raw mut (*data).rng);
    }
    // Choose balanced, left or right heavy trees.
    match test_case % BALANCES {
        0 => {
            // Nothing to do.  Already balanced.
        }
        1 => {
            // Left balanced.
            (*data).leftness = 0.90;
            (*data).rightness = 0.15;
        }
        2 => {
            // Right balanced.
            (*data).leftness = 0.15;
            (*data).rightness = 0.90;
        }
        _ => {
            unreachable!();
        }
    }
    // Must remove the influence of the above decision.
    test_case /= BALANCES;
    // Choose tree length.
    match test_case % TREE_LENGTHS {
        0 => {
            (*data).max_leaves = 16;
            (*data).early_termination_threshold = 0.2;
        }
        1 => {
            (*data).max_leaves = 50;
            (*data).early_termination_threshold = 0.05;
        }
        2 => {
            (*data).max_leaves = 500;
            (*data).early_termination_threshold = 0.03;
        }
        3 => {
            (*data).max_leaves = 5000;
            (*data).early_termination_threshold = 0.001;
        }
        _ => {
            unreachable!();
        }
    }
    // Must remove the influence of the above decision.
    test_case /= TREE_LENGTHS;
    // Choose how much we allow empty nodes, including not at all.
    (*data).empty_leaf_threshold = 0.03 * (test_case % EMPTY_LEAVES) as f64;
}

/// Spin up the rng to a known location that is unique per test.
pub const PER_TEST_JUMP: i32 = 501;

pub unsafe fn build_random_cons_string(test_case: i32, data: *mut ConsStringGenerationData) -> DirectHandle<String> {
    initialize_generation_data(test_case, data);
    DirectHandle::from_handle(construct_random_string(data, 200))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringCharacterStreamRandomTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestStringCharacterStreamRandomTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::printf(c"StringCharacterStreamRandom\n".as_ptr(), rt::va!());
        test_string_character_stream(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(build_random_cons_string), UNIQUE_RANDOM_PARAMETERS * 7);
    }
}

pub static STRINGS_TEST_STRING_CHARACTER_STREAM_RANDOM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_string_character_stream_random_test_test_info() {
    *STRINGS_TEST_STRING_CHARACTER_STREAM_RANDOM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestStringCharacterStreamRandomTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringCharacterStreamRandom".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    873,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                873,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                873,
            ),
            UniquePtrStringsTestStringCharacterStreamRandomTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestStringCharacterStreamRandomTest>>(TestFactoryImplVtable::<StringsTestStringCharacterStreamRandomTest>::new_strings_test_string_character_stream_random_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestStringCharacterStreamRandomTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_STRING_CHARACTER_STREAM_RANDOM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringCharacterStreamRandomTestVtable {
    pub destroy: unsafe fn(*mut StringsTestStringCharacterStreamRandomTest),
    pub delete: unsafe fn(*mut StringsTestStringCharacterStreamRandomTest),
    pub set_up: unsafe fn(*mut StringsTestStringCharacterStreamRandomTest),
    pub tear_down: unsafe fn(*mut StringsTestStringCharacterStreamRandomTest),
    pub test_body: unsafe fn(*mut StringsTestStringCharacterStreamRandomTest),
    pub setup: unsafe fn(*mut StringsTestStringCharacterStreamRandomTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_STRING_CHARACTER_STREAM_RANDOM_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestStringCharacterStreamRandomTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestStringCharacterStreamRandomTestVtable {
        destroy: StringsTestStringCharacterStreamRandomTest::destroy,
        delete: |p0| unsafe {
            StringsTestStringCharacterStreamRandomTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestStringCharacterStreamRandomTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub const DEEP_ONE_BYTE_DEPTH: i32 = 100000;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestDeepOneByteTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestDeepOneByteTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = isolate::Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let foo = new_array::<i8>(DEEP_ONE_BYTE_DEPTH as usize);
        for i in 0..DEEP_ONE_BYTE_DEPTH {
            *foo.offset(i as isize) = *c"foo ".as_ptr().offset((i % 4) as isize);
        }
        let mut string = FactoryBase::<Factory>::new_string_from_one_byte(
            factory as *mut FactoryBase<Factory>,
            one_byte_vector_with_length(foo, DEEP_ONE_BYTE_DEPTH as usize),
            AllocationType::Young,
        )
        .to_handle_checked();
        let foo_string =
            Factory::new_string_from_static_chars::<4>(factory, rt::literal(b"foo\0"), AllocationType::Young);
        let mut i: i32 = 0;
        while i < DEEP_ONE_BYTE_DEPTH {
            string = FactoryBase::<Factory>::new_cons_string_left_handle(
                factory as *mut FactoryBase<Factory>,
                string,
                foo_string,
                AllocationType::Young,
            )
            .to_handle_checked();
            i += 10;
        }
        let flat_string = FactoryBase::<Factory>::new_cons_string_left_handle(
            factory as *mut FactoryBase<Factory>,
            string,
            foo_string,
            AllocationType::Young,
        )
        .to_handle_checked();
        String::flatten_isolate_string_handle(isolate, flat_string, AllocationType::Young);
        for _ in 0..500i32 {
            traverse_first(
                DirectHandle::<String>::from_handle(flat_string),
                DirectHandle::<String>::from_handle(string),
                DEEP_ONE_BYTE_DEPTH,
            );
        }
        delete_array::<i8>(foo);
    }
}

pub static STRINGS_TEST_DEEP_ONE_BYTE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_deep_one_byte_test_test_info() {
    *STRINGS_TEST_DEEP_ONE_BYTE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestDeepOneByteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeepOneByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    881,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                881,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                881,
            ),
            UniquePtrStringsTestDeepOneByteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestDeepOneByteTest>>(
                    TestFactoryImplVtable::<StringsTestDeepOneByteTest>::new_strings_test_deep_one_byte_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestDeepOneByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_DEEP_ONE_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestDeepOneByteTestVtable {
    pub destroy: unsafe fn(*mut StringsTestDeepOneByteTest),
    pub delete: unsafe fn(*mut StringsTestDeepOneByteTest),
    pub set_up: unsafe fn(*mut StringsTestDeepOneByteTest),
    pub tear_down: unsafe fn(*mut StringsTestDeepOneByteTest),
    pub test_body: unsafe fn(*mut StringsTestDeepOneByteTest),
    pub setup: unsafe fn(*mut StringsTestDeepOneByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_DEEP_ONE_BYTE_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestDeepOneByteTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTestDeepOneByteTestVtable {
            destroy: StringsTestDeepOneByteTest::destroy,
            delete: |p0| unsafe {
                StringsTestDeepOneByteTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringsTestDeepOneByteTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestUtf8ConversionTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestUtf8ConversionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Smoke test for converting strings to utf-8.
        let _handle_scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        // A simple one-byte string
        let one_byte_string: *const i8 = c"abcdef12345".as_ptr();
        let len = v8_primitive::String::utf8_length(
            Local::<v8_primitive::String>::arrow(&MaybeLocal::<v8_primitive::String>::to_local_checked(
                &mut v8_primitive::String::new_from_utf8(
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    ),
                    one_byte_string,
                    NewStringType::Normal,
                    rt::strlen(one_byte_string) as i32,
                ),
            )),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        );
        check_eq_3!(rt::strlen(one_byte_string), len, c"strlen(one_byte_string) == len");
        // A mixed one-byte and two-byte string
        // U+02E4 -> CB A4
        // U+0064 -> 64
        // U+12E4 -> E1 8B A4
        // U+0030 -> 30
        // U+3045 -> E3 81 85
        // The characters we expect to be output
        // The number of bytes expected to be written for each length
        let mixed = MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_two_byte(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            MIXED_STRING.p() as *const u16,
            NewStringType::Normal,
            5,
        ));
        let _cmp = cmp_eq_impl_i32_usize(
            10,
            v8_primitive::String::utf8_length(
                Local::<v8_primitive::String>::arrow(&raw const mixed),
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                ),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"10 == mixed->Utf8Length(v8_isolate())");
        // Try encoding the string with all capacities
        rt::local!(buffer, [i8; 11]);
        let no_char: i8 = -1;
        let mut i: i32 = 0;
        while i <= 10 {
            // Clear the buffer before reusing it
            for j in 0..11i32 {
                *(buffer as *mut i8).offset(j as isize) = no_char;
            }
            let written = v8_primitive::String::write_utf8(
                Local::<v8_primitive::String>::arrow(&raw const mixed),
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                ),
                buffer as *mut i8,
                i as usize,
                WriteFlags::NONE as i32,
                std::ptr::null_mut::<usize>(),
            );
            let _cmp = cmp_eq_impl_usize(*(TEST_BODY_LENGTHS.p() as *const u32).offset(i as isize), written);
            rt::check!(_cmp, v8_fatal, c"lengths[i] == written");
            // Check that the contents are correct
            for j in 0..*(TEST_BODY_LENGTHS.p() as *const u32).offset(i as isize) {
                let _cmp = cmp_eq_impl_2(
                    *(AS_UTF8.p() as *const u8).offset(j as isize),
                    *(buffer as *mut i8).offset(j as isize) as u8,
                );
                rt::check!(_cmp, v8_fatal, c"as_utf8[j] == static_cast<unsigned char>(buffer[j])");
            }
            // Check that the rest of the buffer hasn't been touched
            for j in *(TEST_BODY_LENGTHS.p() as *const u32).offset(i as isize)..11 {
                let _cmp = logging::cmp_eq_impl_i8(no_char, *(buffer as *mut i8).offset(j as isize));
                rt::check!(_cmp, v8_fatal, c"kNoChar == buffer[j]");
            }
            i += 1;
        }
    }
}

pub static STRINGS_TEST_UTF8_CONVERSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_utf8_conversion_test_test_info() {
    *STRINGS_TEST_UTF8_CONVERSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestUtf8ConversionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Utf8Conversion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    908,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                908,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                908,
            ),
            UniquePtrStringsTestUtf8ConversionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestUtf8ConversionTest>>(
                    TestFactoryImplVtable::<StringsTestUtf8ConversionTest>::new_strings_test_utf8_conversion_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// A mixed one-byte and two-byte string
/// U+02E4 -> CB A4
/// U+0064 -> 64
/// U+12E4 -> E1 8B A4
/// U+0030 -> 30
/// U+3045 -> E3 81 85
pub static MIXED_STRING: rt::Const<[u16; 5]> = rt::Const::new([0x02E4, 0x0064, 0x12E4, 0x0030, 0x3045]);

/// The characters we expect to be output
pub static AS_UTF8: rt::Const<[u8; 10]> = rt::Const::new([0xCB, 0xA4, 0x64, 0xE1, 0x8B, 0xA4, 0x30, 0xE3, 0x81, 0x85]);

/// The number of bytes expected to be written for each length
pub static TEST_BODY_LENGTHS: rt::Const<[u32; 11]> = rt::Const::new([0, 0, 2, 3, 3, 3, 6, 7, 7, 7, 10]);

impl StringsTestUtf8ConversionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_UTF8_CONVERSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestUtf8ConversionTestVtable {
    pub destroy: unsafe fn(*mut StringsTestUtf8ConversionTest),
    pub delete: unsafe fn(*mut StringsTestUtf8ConversionTest),
    pub set_up: unsafe fn(*mut StringsTestUtf8ConversionTest),
    pub tear_down: unsafe fn(*mut StringsTestUtf8ConversionTest),
    pub test_body: unsafe fn(*mut StringsTestUtf8ConversionTest),
    pub setup: unsafe fn(*mut StringsTestUtf8ConversionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_UTF8_CONVERSION_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestUtf8ConversionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTestUtf8ConversionTestVtable {
            destroy: StringsTestUtf8ConversionTest::destroy,
            delete: |p0| unsafe {
                StringsTestUtf8ConversionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringsTestUtf8ConversionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestUtf8ConversionPerfTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestUtf8ConversionPerfTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Smoke test for converting strings to utf-8.
        let _handle_scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let ascii_string =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"'abc'.repeat(1E6)".as_ptr(),
            )
            .as_string();
        let one_byte_string =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"'\\u0255\\u0254\\u0253'.repeat(1E6)".as_ptr(),
            )
            .as_string();
        let two_byte_string =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"'\\u2255\\u2254\\u2253'.repeat(1E6)".as_ptr(),
            )
            .as_string();
        let surrogate_string =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"'\\u{12345}\\u2244'.repeat(1E6)".as_ptr(),
            )
            .as_string();
        let size: i32 = rt::f64_to_i32(1E7f64);
        let buffer = rt::operator_new(rt::array_size::<i8>(4i32.wrapping_mul(size) as usize, 0)) as *mut i8;
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const ascii_string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"ascii string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
        );
        ElapsedTimer::stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const ascii_string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"ascii string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
        );
        ElapsedTimer::stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const ascii_string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer,
            4i32.wrapping_mul(size) as usize,
            WriteFlags::NONE as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"ascii string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
        );
        ElapsedTimer::stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const one_byte_string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"one byte string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
        );
        ElapsedTimer::stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const one_byte_string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"one byte string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
        );
        ElapsedTimer::stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const one_byte_string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer,
            4i32.wrapping_mul(size) as usize,
            WriteFlags::NONE as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"one byte string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
        );
        ElapsedTimer::stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const two_byte_string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"two byte string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
        );
        ElapsedTimer::stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const two_byte_string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"two byte string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
        );
        ElapsedTimer::stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const two_byte_string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer,
            4i32.wrapping_mul(size) as usize,
            WriteFlags::NONE as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"two byte string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
        );
        ElapsedTimer::stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const surrogate_string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"surrogate string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
        );
        ElapsedTimer::stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const surrogate_string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer,
            size as usize,
            WriteFlags::NONE as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"surrogate string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
        );
        ElapsedTimer::stop(&raw mut timer);
        let mut timer = ElapsedTimer::new();
        ElapsedTimer::start(&raw mut timer);
        v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const surrogate_string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer,
            4i32.wrapping_mul(size) as usize,
            WriteFlags::NONE as i32,
            std::ptr::null_mut::<usize>(),
        );
        rt::printf(
            c"surrogate string %0.3f\n".as_ptr(),
            rt::va!(TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer))),
        );
        ElapsedTimer::stop(&raw mut timer);
        if !buffer.is_null() {
            rt::operator_delete(buffer as *mut rt::c_void);
        }
    }
}

pub static STRINGS_TEST_UTF8_CONVERSION_PERF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_utf8_conversion_perf_test_test_info() {
    *STRINGS_TEST_UTF8_CONVERSION_PERF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestUtf8ConversionPerfTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Utf8ConversionPerf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    953,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                953,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                953,
            ),
            UniquePtrStringsTestUtf8ConversionPerfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestUtf8ConversionPerfTest>>(TestFactoryImplVtable::<StringsTestUtf8ConversionPerfTest>::new_strings_test_utf8_conversion_perf_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestUtf8ConversionPerfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_UTF8_CONVERSION_PERF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestUtf8ConversionPerfTestVtable {
    pub destroy: unsafe fn(*mut StringsTestUtf8ConversionPerfTest),
    pub delete: unsafe fn(*mut StringsTestUtf8ConversionPerfTest),
    pub set_up: unsafe fn(*mut StringsTestUtf8ConversionPerfTest),
    pub tear_down: unsafe fn(*mut StringsTestUtf8ConversionPerfTest),
    pub test_body: unsafe fn(*mut StringsTestUtf8ConversionPerfTest),
    pub setup: unsafe fn(*mut StringsTestUtf8ConversionPerfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_UTF8_CONVERSION_PERF_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestUtf8ConversionPerfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestUtf8ConversionPerfTestVtable {
        destroy: StringsTestUtf8ConversionPerfTest::destroy,
        delete: |p0| unsafe {
            StringsTestUtf8ConversionPerfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestUtf8ConversionPerfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestExternalShortStringAddTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestExternalShortStringAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        // Make sure we cover all always-flat lengths and at least one above.
        let _cmp = cmp_gt_impl_rhs::<u32>(MAX_LENGTH, ConsString::MIN_LENGTH);
        rt::check!(_cmp, v8_fatal, c"kMaxLength > i::ConsString::kMinLength");
        // Allocate two JavaScript arrays for holding short strings.
        let one_byte_external_strings = Array::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            MAX_LENGTH + 1,
        );
        let non_one_byte_external_strings = Array::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            MAX_LENGTH + 1,
        );
        // Generate short one-byte and two-byte external strings.
        let mut i: i32 = 0;
        while i <= MAX_LENGTH {
            let one_byte = new_array::<i8>((i + 1) as usize);
            for j in 0..i {
                *one_byte.offset(j as isize) = b'a' as i8;
            }
            // Terminating '\0' is left out on purpose. It is not required for external
            // string data.
            let one_byte_resource = rt::new_at(
                rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
                OneByteResource::new(one_byte, i as usize),
            );
            let one_byte_external_string =
                MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_external_one_byte(
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    ),
                    one_byte_resource as *mut ExternalOneByteStringResource,
                ));
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Array>::arrow(&raw const one_byte_external_strings) as *mut Object,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local_integer(Integer::make(
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    ),
                    i,
                )),
                Local::<Value>::from_local(one_byte_external_string),
            ));
            let non_one_byte = new_array::<u16>((i + 1) as usize);
            for j in 0..i {
                *non_one_byte.offset(j as isize) = 0x1234;
            }
            // Terminating '\0' is left out on purpose. It is not required for external
            // string data.
            let resource = rt::new_at(
                rt::operator_new(size_of::<Resource>()) as *mut Resource,
                Resource::new(non_one_byte, i as usize),
            );
            let non_one_byte_external_string =
                MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_external_two_byte(
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    ),
                    resource as *mut ExternalStringResource,
                ));
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Array>::arrow(&raw const non_one_byte_external_strings) as *mut Object,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                Local::<Value>::from_local_integer(Integer::make(
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    ),
                    i,
                )),
                Local::<Value>::from_local(non_one_byte_external_string),
            ));
            i += 1;
        }
        // Add the arrays with the short external strings in the global object.
        let global = Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::v8_context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&raw const global),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"external_one_byte".as_ptr(),
            )),
            Local::<Value>::from_local_array(one_byte_external_strings),
        ));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&raw const global),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"external_non_one_byte".as_ptr(),
            )),
            Local::<Value>::from_local_array(non_one_byte_external_strings),
        ));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&raw const global),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"max_length".as_ptr(),
            )),
            Local::<Value>::from_local_integer(Integer::make(
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                ),
                MAX_LENGTH,
            )),
        ));
        // Add short external one-byte and two-byte strings checking the result.
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::run_js(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    *TEST_BODY_SOURCE.p()
                )),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )),
            c"0 == RunJS(source)->Int32Value(v8_context()).FromJust()"
        );
    }
}

pub static STRINGS_TEST_EXTERNAL_SHORT_STRING_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_external_short_string_add_test_test_info() {
    *STRINGS_TEST_EXTERNAL_SHORT_STRING_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestExternalShortStringAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExternalShortStringAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1056,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1056,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1056,
            ),
            UniquePtrStringsTestExternalShortStringAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestExternalShortStringAddTest>>(TestFactoryImplVtable::<StringsTestExternalShortStringAddTest>::new_strings_test_external_short_string_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Make sure we cover all always-flat lengths and at least one above.
pub const MAX_LENGTH: i32 = 20;

/// Add short external one-byte and two-byte strings checking the result.
pub static TEST_BODY_SOURCE: rt::Global<*const i8> = rt::Global::new(c"function test() {  var one_byte_chars = 'aaaaaaaaaaaaaaaaaaaa';  var non_one_byte_chars = '\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234\\u1234';  if (one_byte_chars.length != max_length) return 1;  if (non_one_byte_chars.length != max_length) return 2;  var one_byte = Array(max_length + 1);  var non_one_byte = Array(max_length + 1);  for (var i = 0; i <= max_length; i++) {    one_byte[i] = one_byte_chars.substring(0, i);    non_one_byte[i] = non_one_byte_chars.substring(0, i);  };  for (var i = 0; i <= max_length; i++) {    if (one_byte[i] != external_one_byte[i]) return 3;    if (non_one_byte[i] != external_non_one_byte[i]) return 4;    for (var j = 0; j < i; j++) {      if (external_one_byte[i] !=          (external_one_byte[j] + external_one_byte[i - j])) return 5;      if (external_non_one_byte[i] !=          (external_non_one_byte[j] + external_non_one_byte[i - j])) return 6;      if (non_one_byte[i] != (non_one_byte[j] + non_one_byte[i - j])) return 7;      if (one_byte[i] != (one_byte[j] + one_byte[i - j])) return 8;      if (one_byte[i] != (external_one_byte[j] + one_byte[i - j])) return 9;      if (one_byte[i] != (one_byte[j] + external_one_byte[i - j])) return 10;      if (non_one_byte[i] !=          (external_non_one_byte[j] + non_one_byte[i - j])) return 11;      if (non_one_byte[i] !=          (non_one_byte[j] + external_non_one_byte[i - j])) return 12;    }  }  return 0;};test()".as_ptr());

impl StringsTestExternalShortStringAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_EXTERNAL_SHORT_STRING_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestExternalShortStringAddTestVtable {
    pub destroy: unsafe fn(*mut StringsTestExternalShortStringAddTest),
    pub delete: unsafe fn(*mut StringsTestExternalShortStringAddTest),
    pub set_up: unsafe fn(*mut StringsTestExternalShortStringAddTest),
    pub tear_down: unsafe fn(*mut StringsTestExternalShortStringAddTest),
    pub test_body: unsafe fn(*mut StringsTestExternalShortStringAddTest),
    pub setup: unsafe fn(*mut StringsTestExternalShortStringAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_EXTERNAL_SHORT_STRING_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestExternalShortStringAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestExternalShortStringAddTestVtable {
        destroy: StringsTestExternalShortStringAddTest::destroy,
        delete: |p0| unsafe {
            StringsTestExternalShortStringAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestExternalShortStringAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestReplaceInvalidUtf8Test {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestReplaceInvalidUtf8Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let string =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"'ab\\ud800cd'".as_ptr(),
            )
            .as_string();
        rt::local!(buffer, [i8; 7]);
        rt::memset_inline(buffer as *mut rt::c_void, 0i32, 7usize);
        let mut size = v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer as *mut i8,
            7,
            WriteFlags::REPLACE_INVALID_UTF8 as i32,
            std::ptr::null_mut::<usize>(),
        );
        let _cmp = cmp_eq_impl_i32_usize(7, size);
        rt::check!(_cmp, v8_fatal, c"7 == size");
        check_eq!(
            0,
            rt::memcmp(c"ab�cd".as_ptr() as *const rt::c_void, buffer as *const rt::c_void, 7usize),
            c"0 == memcmp(\"\\x61\\x62\\xef\\xbf\\xbd\\x63\\x64\", buffer, 7)"
        );
        rt::memset_inline(buffer as *mut rt::c_void, 0i32, 7usize);
        size = v8_primitive::String::write_utf8(
            Local::<v8_primitive::String>::arrow(&raw const string),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            buffer as *mut i8,
            6,
            WriteFlags::REPLACE_INVALID_UTF8 as i32,
            std::ptr::null_mut::<usize>(),
        );
        let _cmp = cmp_eq_impl_i32_usize(6, size);
        rt::check!(_cmp, v8_fatal, c"6 == size");
        check_eq!(
            0,
            rt::memcmp(c"ab�c".as_ptr() as *const rt::c_void, buffer as *const rt::c_void, 6usize),
            c"0 == memcmp(\"\\x61\\x62\\xef\\xbf\\xbd\\x63\", buffer, 6)"
        );
    }
}

pub static STRINGS_TEST_REPLACE_INVALID_UTF8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_replace_invalid_utf8_test_test_info() {
    *STRINGS_TEST_REPLACE_INVALID_UTF8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestReplaceInvalidUtf8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReplaceInvalidUtf8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1163,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1163,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1163,
            ),
            UniquePtrStringsTestReplaceInvalidUtf8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestReplaceInvalidUtf8Test>>(TestFactoryImplVtable::<StringsTestReplaceInvalidUtf8Test>::new_strings_test_replace_invalid_utf8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestReplaceInvalidUtf8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_REPLACE_INVALID_UTF8_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestReplaceInvalidUtf8TestVtable {
    pub destroy: unsafe fn(*mut StringsTestReplaceInvalidUtf8Test),
    pub delete: unsafe fn(*mut StringsTestReplaceInvalidUtf8Test),
    pub set_up: unsafe fn(*mut StringsTestReplaceInvalidUtf8Test),
    pub tear_down: unsafe fn(*mut StringsTestReplaceInvalidUtf8Test),
    pub test_body: unsafe fn(*mut StringsTestReplaceInvalidUtf8Test),
    pub setup: unsafe fn(*mut StringsTestReplaceInvalidUtf8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_REPLACE_INVALID_UTF8_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestReplaceInvalidUtf8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestReplaceInvalidUtf8TestVtable {
        destroy: StringsTestReplaceInvalidUtf8Test::destroy,
        delete: |p0| unsafe {
            StringsTestReplaceInvalidUtf8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestReplaceInvalidUtf8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestJSONStringifyWellFormedTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestJSONStringifyWellFormedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let context = WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::v8_context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        // Test some leading surrogates (U+D800 to U+DBFF).
        // U+D800
        check_eq_2!(t, 0, strcmp(c"\"\\ud800\"".as_ptr(), Utf8Value::deref({
                Utf8Value::construct(t.p(), WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"JSON.stringify('\\uD800')".as_ptr()));
                t.live()
            })), c"0 == strcmp(\"\\\"\\\\ud800\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uD800')\")))");
        let json = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\"\\ud800\"".as_ptr());
        let parsed = MaybeLocal::<Value>::to_local_checked(&mut JSON::parse(
            context,
            json,
            optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<v8_primitive::String>::arrow(&MaybeLocal::<v8_primitive::String>::to_local_checked(
                    &mut JSON::stringify(context, parsed, Local::<v8_primitive::String>::new())
                )) as *const Value,
                context,
                Local::<Value>::from_local(json)
            )),
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // U+DAAA
        check_eq_2!(t, 0, strcmp(c"\"\\udaaa\"".as_ptr(), Utf8Value::deref({
                Utf8Value::construct(t.p(), WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"JSON.stringify('\\uDAAA')".as_ptr()));
                t.live()
            })), c"0 == strcmp(\"\\\"\\\\udaaa\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDAAA')\")))");
        let json = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\"\\udaaa\"".as_ptr());
        let parsed = MaybeLocal::<Value>::to_local_checked(&mut JSON::parse(
            context,
            json,
            optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<v8_primitive::String>::arrow(&MaybeLocal::<v8_primitive::String>::to_local_checked(
                    &mut JSON::stringify(context, parsed, Local::<v8_primitive::String>::new())
                )) as *const Value,
                context,
                Local::<Value>::from_local(json)
            )),
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // U+DBFF
        check_eq_2!(t, 0, strcmp(c"\"\\udbff\"".as_ptr(), Utf8Value::deref({
                Utf8Value::construct(t.p(), WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"JSON.stringify('\\uDBFF')".as_ptr()));
                t.live()
            })), c"0 == strcmp(\"\\\"\\\\udbff\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDBFF')\")))");
        let json = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\"\\udbff\"".as_ptr());
        let parsed = MaybeLocal::<Value>::to_local_checked(&mut JSON::parse(
            context,
            json,
            optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<v8_primitive::String>::arrow(&MaybeLocal::<v8_primitive::String>::to_local_checked(
                    &mut JSON::stringify(context, parsed, Local::<v8_primitive::String>::new())
                )) as *const Value,
                context,
                Local::<Value>::from_local(json)
            )),
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // Test some trailing surrogates (U+DC00 to U+DFFF).
        // U+DC00
        check_eq_2!(t, 0, strcmp(c"\"\\udc00\"".as_ptr(), Utf8Value::deref({
                Utf8Value::construct(t.p(), WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"JSON.stringify('\\uDC00')".as_ptr()));
                t.live()
            })), c"0 == strcmp(\"\\\"\\\\udc00\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDC00')\")))");
        let json = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\"\\udc00\"".as_ptr());
        let parsed = MaybeLocal::<Value>::to_local_checked(&mut JSON::parse(
            context,
            json,
            optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<v8_primitive::String>::arrow(&MaybeLocal::<v8_primitive::String>::to_local_checked(
                    &mut JSON::stringify(context, parsed, Local::<v8_primitive::String>::new())
                )) as *const Value,
                context,
                Local::<Value>::from_local(json)
            )),
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // U+DDDD
        check_eq_2!(t, 0, strcmp(c"\"\\udddd\"".as_ptr(), Utf8Value::deref({
                Utf8Value::construct(t.p(), WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"JSON.stringify('\\uDDDD')".as_ptr()));
                t.live()
            })), c"0 == strcmp(\"\\\"\\\\udddd\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDDDD')\")))");
        let json = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\"\\udddd\"".as_ptr());
        let parsed = MaybeLocal::<Value>::to_local_checked(&mut JSON::parse(
            context,
            json,
            optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<v8_primitive::String>::arrow(&MaybeLocal::<v8_primitive::String>::to_local_checked(
                    &mut JSON::stringify(context, parsed, Local::<v8_primitive::String>::new())
                )) as *const Value,
                context,
                Local::<Value>::from_local(json)
            )),
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
        // U+DFFF
        check_eq_2!(t, 0, strcmp(c"\"\\udfff\"".as_ptr(), Utf8Value::deref({
                Utf8Value::construct(t.p(), WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"JSON.stringify('\\uDFFF')".as_ptr()));
                t.live()
            })), c"0 == strcmp(\"\\\"\\\\udfff\\\"\", *v8::String::Utf8Value( v8_isolate(), RunJS(\"JSON.stringify('\\\\uDFFF')\")))");
        let json = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"\"\\udfff\"".as_ptr());
        let parsed = MaybeLocal::<Value>::to_local_checked(&mut JSON::parse(
            context,
            json,
            optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::from_nullopt_t(NULLOPT),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<v8_primitive::String>::arrow(&MaybeLocal::<v8_primitive::String>::to_local_checked(
                    &mut JSON::stringify(context, parsed, Local::<v8_primitive::String>::new())
                )) as *const Value,
                context,
                Local::<Value>::from_local(json)
            )),
            c"v8::JSON::Stringify(context, parsed) .ToLocalChecked() ->Equals(context, json) .FromJust()"
        );
    }
}

pub static STRINGS_TEST_JSON_STRINGIFY_WELL_FORMED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_json_stringify_well_formed_test_test_info() {
    *STRINGS_TEST_JSON_STRINGIFY_WELL_FORMED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestJSONStringifyWellFormedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JSONStringifyWellFormed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1180,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1180,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1180,
            ),
            UniquePtrStringsTestJSONStringifyWellFormedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestJSONStringifyWellFormedTest>>(TestFactoryImplVtable::<StringsTestJSONStringifyWellFormedTest>::new_strings_test_json_stringify_well_formed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestJSONStringifyWellFormedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_JSON_STRINGIFY_WELL_FORMED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestJSONStringifyWellFormedTestVtable {
    pub destroy: unsafe fn(*mut StringsTestJSONStringifyWellFormedTest),
    pub delete: unsafe fn(*mut StringsTestJSONStringifyWellFormedTest),
    pub set_up: unsafe fn(*mut StringsTestJSONStringifyWellFormedTest),
    pub tear_down: unsafe fn(*mut StringsTestJSONStringifyWellFormedTest),
    pub test_body: unsafe fn(*mut StringsTestJSONStringifyWellFormedTest),
    pub setup: unsafe fn(*mut StringsTestJSONStringifyWellFormedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_JSON_STRINGIFY_WELL_FORMED_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestJSONStringifyWellFormedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestJSONStringifyWellFormedTestVtable {
        destroy: StringsTestJSONStringifyWellFormedTest::destroy,
        delete: |p0| unsafe {
            StringsTestJSONStringifyWellFormedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestJSONStringifyWellFormedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCachedHashOverflowTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestCachedHashOverflowTest {
    pub unsafe fn test_body(this: *mut Self) {
        // We incorrectly allowed strings to be tagged as array indices even if their
        // values didn't fit in the hash field.
        // See http://code.google.com/p/v8/issues/detail?id=728
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handle_scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        // Lines must be executed sequentially. Combining them into one script
        // makes the bug go away.
        let mut lines: [*const i8; 7] = [
            c"var x = [];".as_ptr(),
            c"x[4] = 42;".as_ptr(),
            c"var s = \"1073741828\";".as_ptr(),
            c"x[s];".as_ptr(),
            c"x[s] = 37;".as_ptr(),
            c"x[4];".as_ptr(),
            c"x[s];".as_ptr(),
        ];
        let fortytwo = Handle::<Smi>::with_object_smi(Smi::from_int(42), isolate);
        let thirtyseven = Handle::<Smi>::with_object_smi(Smi::from_int(37), isolate);
        let mut results: [Handle<objects::Object>; 7] = [
            Handle::<objects::Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Handle::<objects::Object>::from_handle::<Smi>(fortytwo),
            Handle::<objects::Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Handle::<objects::Object>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            Handle::<objects::Object>::from_handle::<Smi>(thirtyseven),
            Handle::<objects::Object>::from_handle::<Smi>(fortytwo),
            Handle::<objects::Object>::from_handle::<Smi>(/* Bug yielded 42 here. */ thirtyseven),
        ];
        let context = WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::v8_context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        let mut i: usize = 0;
        while i < arraysize!(lines) {
            let line = *(&raw mut lines as *mut *const i8).add(i);
            rt::printf(c"%s\n".as_ptr(), rt::va!(line));
            let result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                    context,
                    MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        ),
                        line,
                        NewStringType::Normal,
                        -1,
                    )),
                    std::ptr::null_mut::<ScriptOrigin>(),
                ))),
                context,
            ));
            check_eq_4!(
                is_undefined_object((*(&raw mut results as *mut Handle<objects::Object>).add(i)).deref_object()),
                Value::is_undefined(Local::<Value>::arrow(&raw const result)),
                c"IsUndefined(*results[i]) == result->IsUndefined()"
            );
            check_eq_4!(
                is_number((*(&raw mut results as *mut Handle<objects::Object>).add(i)).deref_object()),
                Value::is_number(Local::<Value>::arrow(&raw const result)),
                c"IsNumber(*results[i]) == result->IsNumber()"
            );
            if Value::is_number(Local::<Value>::arrow(&raw const result)) {
                let mut value: i32 = 0;
                check!(
                    objects::Object::to_int32_object(
                        (*(&raw mut results as *mut Handle<objects::Object>).add(i)).deref_object(),
                        &raw mut value
                    ),
                    c"Object::ToInt32(*results[i], &value)"
                );
                check_eq!(
                    value,
                    Int32::value(Local::<Int32>::arrow(&MaybeLocal::<Int32>::to_local_checked(&mut Value::to_int32(
                        Local::<Value>::arrow(&raw const result),
                        context
                    )))),
                    c"value == result->ToInt32(context).ToLocalChecked()->Value()"
                );
            }
            i += 1;
        }
    }
}

pub static STRINGS_TEST_CACHED_HASH_OVERFLOW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_cached_hash_overflow_test_test_info() {
    *STRINGS_TEST_CACHED_HASH_OVERFLOW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestCachedHashOverflowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CachedHashOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1265,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1265,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1265,
            ),
            UniquePtrStringsTestCachedHashOverflowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestCachedHashOverflowTest>>(TestFactoryImplVtable::<StringsTestCachedHashOverflowTest>::new_strings_test_cached_hash_overflow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestCachedHashOverflowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_CACHED_HASH_OVERFLOW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCachedHashOverflowTestVtable {
    pub destroy: unsafe fn(*mut StringsTestCachedHashOverflowTest),
    pub delete: unsafe fn(*mut StringsTestCachedHashOverflowTest),
    pub set_up: unsafe fn(*mut StringsTestCachedHashOverflowTest),
    pub tear_down: unsafe fn(*mut StringsTestCachedHashOverflowTest),
    pub test_body: unsafe fn(*mut StringsTestCachedHashOverflowTest),
    pub setup: unsafe fn(*mut StringsTestCachedHashOverflowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_CACHED_HASH_OVERFLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestCachedHashOverflowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestCachedHashOverflowTestVtable {
        destroy: StringsTestCachedHashOverflowTest::destroy,
        delete: |p0| unsafe {
            StringsTestCachedHashOverflowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestCachedHashOverflowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestSliceFromConsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestSliceFromConsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !FlagValues::STRING_SLICES.to_bool() {
            return;
        }
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let string = Factory::new_string_from_static_chars::<19>(
            factory,
            rt::literal(b"parentparentparent\0"),
            AllocationType::Young,
        );
        let parent = FactoryBase::<Factory>::new_cons_string_left_handle(
            factory as *mut FactoryBase<Factory>,
            string,
            string,
            AllocationType::Young,
        )
        .to_handle_checked();
        check!(is_cons_string(parent.deref().base), c"IsConsString(*parent)");
        check!(!String::is_flat(parent.arrow().arrow()), c"!parent->IsFlat()");
        let slice = DirectHandle::<String>::from_handle(Factory::new_sub_string_handle(factory, parent, 1, 25));
        // After slicing, the original string becomes a flat cons.
        check!(String::is_flat(parent.arrow().arrow()), c"parent->IsFlat()");
        check!(is_sliced_string_heap_object(slice.deref().base), c"IsSlicedString(*slice)");
        // TODO(leszeks): Remove Tagged cast when .first() returns a Tagged.
        // Parent could have been short-circuited.
        let _cmp = cmp_eq_impl_tagged_tagged_2::<String, String>(
            SlicedString::parent(
                cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>(slice.deref()).arrow(),
            ),
            if is_cons_string(parent.deref().base) {
                ConsString::first(
                    cast::<Tagged<String>, Tagged<ConsString>, ConsString, String>(parent.deref()).arrow(),
                )
            } else {
                parent.deref()
            },
        );
        rt::check!(_cmp, v8_fatal, c"Cast<SlicedString>(*slice)->parent() == IsConsString(*parent) ? Tagged(Cast<ConsString>(*parent)->first()) : *parent");
        check!(
            is_seq_string_heap_object(
                SlicedString::parent(
                    cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>(slice.deref()).arrow()
                )
                .base
            ),
            c"IsSeqString(Cast<SlicedString>(*slice)->parent())"
        );
        check!(String::is_flat(slice.arrow().arrow().arrow()), c"slice->IsFlat()");
    }
}

pub static STRINGS_TEST_SLICE_FROM_CONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_slice_from_cons_test_test_info() {
    *STRINGS_TEST_SLICE_FROM_CONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestSliceFromConsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SliceFromCons".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1311,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1311,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1311,
            ),
            UniquePtrStringsTestSliceFromConsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestSliceFromConsTest>>(
                    TestFactoryImplVtable::<StringsTestSliceFromConsTest>::new_strings_test_slice_from_cons_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestSliceFromConsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_SLICE_FROM_CONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestSliceFromConsTestVtable {
    pub destroy: unsafe fn(*mut StringsTestSliceFromConsTest),
    pub delete: unsafe fn(*mut StringsTestSliceFromConsTest),
    pub set_up: unsafe fn(*mut StringsTestSliceFromConsTest),
    pub tear_down: unsafe fn(*mut StringsTestSliceFromConsTest),
    pub test_body: unsafe fn(*mut StringsTestSliceFromConsTest),
    pub setup: unsafe fn(*mut StringsTestSliceFromConsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_SLICE_FROM_CONS_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestSliceFromConsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTestSliceFromConsTestVtable {
            destroy: StringsTestSliceFromConsTest::destroy,
            delete: |p0| unsafe {
                StringsTestSliceFromConsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringsTestSliceFromConsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteVectorResource {
    pub base: ExternalOneByteStringResource,
    pub data: ConstVector<i8>,
}

impl OneByteVectorResource {
    #[inline]
    pub unsafe fn new(vector: ConstVector<i8>) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data: vector };
        this.base.base.vptr = &raw const ONE_BYTE_VECTOR_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).data.length() as usize }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data.begin() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OneByteVectorResourceVtable {
    pub destroy: unsafe fn(*mut OneByteVectorResource),
    pub delete: unsafe fn(*mut OneByteVectorResource),
    pub is_cacheable: unsafe fn(*const OneByteVectorResource) -> bool,
    pub unaccount: unsafe fn(*mut OneByteVectorResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const OneByteVectorResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const OneByteVectorResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut OneByteVectorResource),
    pub lock: unsafe fn(*const OneByteVectorResource),
    pub unlock: unsafe fn(*const OneByteVectorResource),
    pub data: unsafe fn(*const OneByteVectorResource) -> *const i8,
    pub length: unsafe fn(*const OneByteVectorResource) -> usize,
}

pub static ONE_BYTE_VECTOR_RESOURCE_VTABLE: rt::Const<(rt::VTable<OneByteVectorResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OneByteVectorResourceVtable {
            destroy: OneByteVectorResource::destroy,
            delete: |p0| unsafe {
                OneByteVectorResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: OneByteVectorResource::data,
            length: OneByteVectorResource::length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestInternalizeExternalTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            stress_incremental_marking =
                FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).stress_incremental_marking, false)
        );
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = isolate::Isolate::factory(isolate);
        // This won't leak; the external string mechanism will call Dispose() on it.
        let resource = rt::new_at(
            rt::operator_new(size_of::<OneByteVectorResource>()) as *mut OneByteVectorResource,
            OneByteVectorResource::new(ConstVector::<i8>::with_data(c"prop-1234".as_ptr(), 9)),
        );
        {
            let _scope = rt::scoped(HandleScope::new(
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                ),
            ));
            let ext_string =
                MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_external_one_byte(
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    ),
                    resource as *mut ExternalOneByteStringResource,
                ));
            let string = Utils::open_handle_ptr(Local::<v8_primitive::String>::deref(&raw const ext_string));
            check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
            check!(!is_internalized_string_heap_object(string.deref().base), c"!IsInternalizedString(*string)");
            check!(
                !HeapLayout::in_young_generation_heap_object(string.deref().base),
                c"!i::HeapLayout::InYoungGeneration(*string)"
            );
            isolate::Isolate::string_table(isolate);
            let _cmp = cmp_eq_impl_usize_2(
                StringTable::try_string_to_index_or_lookup_existing(
                    isolate,
                    HeapObject::ptr(string.arrow().arrow() as *const HeapObject),
                ),
                Smi::from_int(NOT_FOUND).base.ptr(),
            );
            rt::check!(_cmp, v8_fatal, c"isolate->string_table()->TryStringToIndexOrLookupExisting( isolate, string->ptr()) == Smi::FromInt(ResultSentinel::kNotFound).ptr()");
            Factory::internalize_name_string(factory, string);
            check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
            check!(is_internalized_string_heap_object(string.deref().base), c"IsInternalizedString(*string)");
            check!(
                !HeapLayout::in_young_generation_heap_object(string.deref().base),
                c"!i::HeapLayout::InYoungGeneration(*string)"
            );
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_internalize_external_test_test_info() {
    *STRINGS_TEST_INTERNALIZE_EXTERNAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestInternalizeExternalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizeExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1347,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1347,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1347,
            ),
            UniquePtrStringsTestInternalizeExternalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestInternalizeExternalTest>>(TestFactoryImplVtable::<StringsTestInternalizeExternalTest>::new_strings_test_internalize_external_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestInternalizeExternalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_INTERNALIZE_EXTERNAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInternalizeExternalTest),
    pub delete: unsafe fn(*mut StringsTestInternalizeExternalTest),
    pub set_up: unsafe fn(*mut StringsTestInternalizeExternalTest),
    pub tear_down: unsafe fn(*mut StringsTestInternalizeExternalTest),
    pub test_body: unsafe fn(*mut StringsTestInternalizeExternalTest),
    pub setup: unsafe fn(*mut StringsTestInternalizeExternalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInternalizeExternalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestInternalizeExternalTestVtable {
        destroy: StringsTestInternalizeExternalTest::destroy,
        delete: |p0| unsafe {
            StringsTestInternalizeExternalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestInternalizeExternalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestRegress1402187Test {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestRegress1402187Test {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = isolate::Isolate::factory(isolate);
        // This won't leak; the external string mechanism will call Dispose() on it.
        let resource = rt::new_at(
            rt::operator_new(size_of::<OneByteVectorResource>()) as *mut OneByteVectorResource,
            OneByteVectorResource::new(ConstVector::<i8>::with_data(EXT_STRING_CONTENT.p() as *const i8, 19)),
        );
        let fake_hash = Name::create_hash_field_value(4711, HashFieldType::Hash);
        {
            let _scope = rt::scoped(HandleScope::new(
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                ),
            ));
            // Internalize a string with the same hash to ensure collision.
            let intern = FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                c"internalized1234567".as_ptr(),
                AllocationType::Old,
            );
            Name::set_raw_hash_field(intern.arrow().arrow() as *mut Name, fake_hash);
            Factory::internalize_name_string(factory, intern);
            check!(is_internalized_string_heap_object(intern.deref().base), c"IsInternalizedString(*intern)");
            let ext_string =
                Utils::to_local::<String, v8_primitive::String>(FactoryBase::<Factory>::new_string_from_ascii_checked(
                    factory as *mut FactoryBase<Factory>,
                    EXT_STRING_CONTENT.p() as *const i8,
                    AllocationType::Old,
                ));
            check!(
                v8_primitive::String::make_external_isolate_external_one_byte_string_resource(
                    Local::<v8_primitive::String>::arrow(&raw const ext_string),
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                        this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                    ),
                    resource as *mut ExternalOneByteStringResource
                ),
                c"ext_string->MakeExternal(v8_isolate(), resource)"
            );
            let mut string = Utils::open_handle_ptr(Local::<v8_primitive::String>::deref(&raw const ext_string));
            Name::set_raw_hash_field(string.arrow().arrow() as *mut Name, fake_hash);
            check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
            check!(
                !StringShape::new(string.deref()).is_uncached_external(),
                c"!StringShape(*string).IsUncachedExternal()"
            );
            check!(!is_internalized_string_heap_object(string.deref().base), c"!IsInternalizedString(*string)");
            check!(
                !String::equals_isolate(
                    isolate,
                    DirectHandle::<String>::from_handle(string),
                    DirectHandle::<String>::from_handle(intern)
                ),
                c"!String::Equals(isolate, string, intern)"
            );
            check_eq_2!(
                Name::hash(string.arrow().arrow() as *const Name),
                Name::hash(intern.arrow().arrow() as *const Name),
                c"string->hash() == intern->hash()"
            );
            check_eq_2!(
                String::length(string.arrow().arrow()),
                String::length(intern.arrow().arrow()),
                c"string->length() == intern->length()"
            );
            isolate::Isolate::string_table(isolate);
            let _cmp = cmp_eq_impl_usize_2(
                StringTable::try_string_to_index_or_lookup_existing(
                    isolate,
                    HeapObject::ptr(string.arrow().arrow() as *const HeapObject),
                ),
                Smi::from_int(NOT_FOUND).base.ptr(),
            );
            rt::check!(_cmp, v8_fatal, c"isolate->string_table()->TryStringToIndexOrLookupExisting( isolate, string->ptr()) == Smi::FromInt(ResultSentinel::kNotFound).ptr()");
            string = Factory::internalize_string_string(factory, string);
            check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
            check!(is_internalized_string_heap_object(string.deref().base), c"IsInternalizedString(*string)");
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
    }
}

pub static STRINGS_TEST_REGRESS1402187_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_regress1402187_test_test_info() {
    *STRINGS_TEST_REGRESS1402187_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestRegress1402187Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress1402187".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1376,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1376,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1376,
            ),
            UniquePtrStringsTestRegress1402187Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestRegress1402187Test>>(
                    TestFactoryImplVtable::<StringsTestRegress1402187Test>::new_strings_test_regress1402187_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// This won't leak; the external string mechanism will call Dispose() on it.
pub static EXT_STRING_CONTENT: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"prop-1234567890asdf"));

impl StringsTestRegress1402187Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_REGRESS1402187_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestRegress1402187TestVtable {
    pub destroy: unsafe fn(*mut StringsTestRegress1402187Test),
    pub delete: unsafe fn(*mut StringsTestRegress1402187Test),
    pub set_up: unsafe fn(*mut StringsTestRegress1402187Test),
    pub tear_down: unsafe fn(*mut StringsTestRegress1402187Test),
    pub test_body: unsafe fn(*mut StringsTestRegress1402187Test),
    pub setup: unsafe fn(*mut StringsTestRegress1402187Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_REGRESS1402187_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestRegress1402187TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTestRegress1402187TestVtable {
            destroy: StringsTestRegress1402187Test::destroy,
            delete: |p0| unsafe {
                StringsTestRegress1402187Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringsTestRegress1402187Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestSliceFromExternalTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestSliceFromExternalTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !FlagValues::STRING_SLICES.to_bool() {
            return;
        }
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let mut resource =
            OneByteVectorResource::new(ConstVector::<i8>::with_data(c"abcdefghijklmnopqrstuvwxyz".as_ptr(), 26));
        let string = Factory::new_external_string_from_one_byte(
            factory,
            &raw mut resource as *mut ExternalOneByteStringResource,
        )
        .to_handle_checked();
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        let slice = DirectHandle::<String>::from_handle(Factory::new_sub_string_handle(factory, string, 1, 25));
        check!(is_sliced_string_heap_object(slice.deref().base), c"IsSlicedString(*slice)");
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<String, String>(
            SlicedString::parent(
                cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>(slice.deref()).arrow(),
            ),
            string.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"Cast<SlicedString>(*slice)->parent() == *string");
        check!(
            is_external_string_heap_object(
                SlicedString::parent(
                    cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>(slice.deref()).arrow()
                )
                .base
            ),
            c"IsExternalString(Cast<SlicedString>(*slice)->parent())"
        );
        check!(String::is_flat(slice.arrow().arrow().arrow()), c"slice->IsFlat()");
        // This avoids the GC from trying to free stack allocated resources.
        ExternalString::release_resource_for_testing(cast::<Handle<String>, Handle<ExternalString>, ExternalString, String>(string).arrow().arrow(), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
    }
}

pub static STRINGS_TEST_SLICE_FROM_EXTERNAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_slice_from_external_test_test_info() {
    *STRINGS_TEST_SLICE_FROM_EXTERNAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestSliceFromExternalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SliceFromExternal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1419,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1419,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1419,
            ),
            UniquePtrStringsTestSliceFromExternalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestSliceFromExternalTest>>(TestFactoryImplVtable::<StringsTestSliceFromExternalTest>::new_strings_test_slice_from_external_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestSliceFromExternalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_SLICE_FROM_EXTERNAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestSliceFromExternalTestVtable {
    pub destroy: unsafe fn(*mut StringsTestSliceFromExternalTest),
    pub delete: unsafe fn(*mut StringsTestSliceFromExternalTest),
    pub set_up: unsafe fn(*mut StringsTestSliceFromExternalTest),
    pub tear_down: unsafe fn(*mut StringsTestSliceFromExternalTest),
    pub test_body: unsafe fn(*mut StringsTestSliceFromExternalTest),
    pub setup: unsafe fn(*mut StringsTestSliceFromExternalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_SLICE_FROM_EXTERNAL_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestSliceFromExternalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestSliceFromExternalTestVtable {
        destroy: StringsTestSliceFromExternalTest::destroy,
        delete: |p0| unsafe {
            StringsTestSliceFromExternalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestSliceFromExternalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn externalize_during_json_stringify_callback(args: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(args);
    let context = Isolate::get_current_context(isolate);
    let key = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            context,
            v8_primitive::String::new_from_utf8_literal_with_type::<2, 2>(
                isolate,
                rt::literal(b"p\0"),
                NewStringType::Normal,
            ),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        context,
    ));
    let resource = rt::new_at(
        rt::operator_new(size_of::<OneByteVectorResource>()) as *mut OneByteVectorResource,
        OneByteVectorResource::new(ConstVector::<i8>::with_data(
            EXTERNALIZE_DURING_JSON_STRINGIFY_CALLBACK_EXT_STRING_CONTENT.p() as *const i8,
            19,
        )),
    );
    check!(
        v8_primitive::String::make_external_isolate_external_one_byte_string_resource(
            v8_primitive::String::cast(Local::<Value>::deref(&raw const key) as *mut Data),
            isolate,
            resource as *mut ExternalOneByteStringResource
        ),
        c"v8::String::Cast(*key)->MakeExternal(isolate, resource)"
    );
}

pub static EXTERNALIZE_DURING_JSON_STRINGIFY_CALLBACK_EXT_STRING_CONTENT: rt::Const<[i8; 20]> =
    rt::Const::new(rt::chars(b"prop-1234567890asdf"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestExternalizeDuringJsonStringifyTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestExternalizeDuringJsonStringifyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let global = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            isolate,
            c"callExternal".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(externalize_during_json_stringify_callback),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        let local_context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(local_context));
        let stringified = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::run_js_context(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            local_context,
            TEST_BODY_SCRIPT.p() as *const i8,
        );
        check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<v8_primitive::String>::arrow(&v8_primitive::String::new_from_utf8_literal_with_type::<59, 59>(isolate, rt::literal(b"[{\"prop-1234567890asdf\":3},null,{\"prop-1234567890asdf\":4}]\0"), NewStringType::Normal)) as *const Value, local_context, stringified)), c"v8::String::NewFromUtf8Literal( isolate, R\"([{\"prop-1234567890asdf\":3},null,{\"prop-1234567890asdf\":4}])\") ->Equals(local_context, stringified) .FromJust()");
    }
}

pub static STRINGS_TEST_EXTERNALIZE_DURING_JSON_STRINGIFY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_externalize_during_json_stringify_test_test_info() {
    *STRINGS_TEST_EXTERNALIZE_DURING_JSON_STRINGIFY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestExternalizeDuringJsonStringifyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExternalizeDuringJsonStringify".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1454,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1454,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1454,
            ),
            UniquePtrStringsTestExternalizeDuringJsonStringifyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestExternalizeDuringJsonStringifyTest>>(TestFactoryImplVtable::<StringsTestExternalizeDuringJsonStringifyTest>::new_strings_test_externalize_during_json_stringify_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_SCRIPT: rt::Const<[i8; 136]> = rt::Const::new(rt::chars(b"\n    var p = \"prop-1234567890asdf\";\n    JSON.stringify([\n      { [p]: 3 },\n      { toJSON: callExternal },\n      { [p]: 4 },\n    ]);\n  "));

impl StringsTestExternalizeDuringJsonStringifyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_EXTERNALIZE_DURING_JSON_STRINGIFY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestExternalizeDuringJsonStringifyTestVtable {
    pub destroy: unsafe fn(*mut StringsTestExternalizeDuringJsonStringifyTest),
    pub delete: unsafe fn(*mut StringsTestExternalizeDuringJsonStringifyTest),
    pub set_up: unsafe fn(*mut StringsTestExternalizeDuringJsonStringifyTest),
    pub tear_down: unsafe fn(*mut StringsTestExternalizeDuringJsonStringifyTest),
    pub test_body: unsafe fn(*mut StringsTestExternalizeDuringJsonStringifyTest),
    pub setup: unsafe fn(*mut StringsTestExternalizeDuringJsonStringifyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_EXTERNALIZE_DURING_JSON_STRINGIFY_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestExternalizeDuringJsonStringifyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestExternalizeDuringJsonStringifyTestVtable {
        destroy: StringsTestExternalizeDuringJsonStringifyTest::destroy,
        delete: |p0| unsafe {
            StringsTestExternalizeDuringJsonStringifyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestExternalizeDuringJsonStringifyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestTrivialSliceTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestTrivialSliceTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This tests whether a slice that contains the entire parent string
        // actually creates a new string (it should not).
        if !FlagValues::STRING_SLICES.to_bool() {
            return;
        }
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let init: *const i8 = c"var str = 'abcdefghijklmnopqrstuvwxyz';".as_ptr();
        let check: *const i8 = c"str.slice(0,26)".as_ptr();
        let crosscheck: *const i8 = c"str.slice(1,25)".as_ptr();
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            init,
        );
        let mut result =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                check,
            );
        check!(Value::is_string(Local::<Value>::arrow(&raw const result)), c"result->IsString()");
        let mut string =
            Utils::open_handle_ptr(v8_primitive::String::cast(Local::<Value>::deref(&raw const result) as *mut Data));
        check!(!is_sliced_string_heap_object(string.deref().base), c"!IsSlicedString(*string)");
        string = Factory::new_sub_string_handle(factory, string, 0, 26);
        check!(!is_sliced_string_heap_object(string.deref().base), c"!IsSlicedString(*string)");
        result =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                crosscheck,
            );
        check!(Value::is_string(Local::<Value>::arrow(&raw const result)), c"result->IsString()");
        string =
            Utils::open_handle_ptr(v8_primitive::String::cast(Local::<Value>::deref(&raw const result) as *mut Data));
        check!(is_sliced_string_heap_object(string.deref().base), c"IsSlicedString(*string)");
        check_eq!(
            0,
            strcmp(
                c"bcdefghijklmnopqrstuvwxy".as_ptr(),
                rt::scoped(String::to_c_string(string.arrow().arrow(), std::ptr::null_mut::<usize>())).0.get()
            ),
            c"0 == strcmp(\"bcdefghijklmnopqrstuvwxy\", string->ToCString().get())"
        );
    }
}

pub static STRINGS_TEST_TRIVIAL_SLICE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_trivial_slice_test_test_info() {
    *STRINGS_TEST_TRIVIAL_SLICE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestTrivialSliceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TrivialSlice".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1480,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1480,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1480,
            ),
            UniquePtrStringsTestTrivialSliceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestTrivialSliceTest>>(
                    TestFactoryImplVtable::<StringsTestTrivialSliceTest>::new_strings_test_trivial_slice_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestTrivialSliceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_TRIVIAL_SLICE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestTrivialSliceTestVtable {
    pub destroy: unsafe fn(*mut StringsTestTrivialSliceTest),
    pub delete: unsafe fn(*mut StringsTestTrivialSliceTest),
    pub set_up: unsafe fn(*mut StringsTestTrivialSliceTest),
    pub tear_down: unsafe fn(*mut StringsTestTrivialSliceTest),
    pub test_body: unsafe fn(*mut StringsTestTrivialSliceTest),
    pub setup: unsafe fn(*mut StringsTestTrivialSliceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_TRIVIAL_SLICE_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestTrivialSliceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTestTrivialSliceTestVtable {
            destroy: StringsTestTrivialSliceTest::destroy,
            delete: |p0| unsafe {
                StringsTestTrivialSliceTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringsTestTrivialSliceTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestSliceFromSliceTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestSliceFromSliceTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This tests whether a slice that contains the entire parent string
        // actually creates a new string (it should not).
        if !FlagValues::STRING_SLICES.to_bool() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let init: *const i8 = c"var str = 'abcdefghijklmnopqrstuvwxyz';".as_ptr();
        let slice: *const i8 = c"var slice = ''; slice = str.slice(1,-1); slice".as_ptr();
        let slice_from_slice: *const i8 = c"slice.slice(1,-1);".as_ptr();
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            init,
        );
        let mut result =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                slice,
            );
        check!(Value::is_string(Local::<Value>::arrow(&raw const result)), c"result->IsString()");
        let mut string = Utils::open_direct_handle_string(v8_primitive::String::cast(Local::<Value>::deref(
            &raw const result,
        ) as *mut Data));
        check!(is_sliced_string_heap_object(string.deref().base), c"IsSlicedString(*string)");
        check!(
            is_seq_string_heap_object(
                SlicedString::parent(
                    cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>(string.deref()).arrow()
                )
                .base
            ),
            c"IsSeqString(Cast<SlicedString>(*string)->parent())"
        );
        check_eq!(
            0,
            strcmp(
                c"bcdefghijklmnopqrstuvwxy".as_ptr(),
                rt::scoped(String::to_c_string(string.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get()
            ),
            c"0 == strcmp(\"bcdefghijklmnopqrstuvwxy\", string->ToCString().get())"
        );
        result =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                slice_from_slice,
            );
        check!(Value::is_string(Local::<Value>::arrow(&raw const result)), c"result->IsString()");
        string = Utils::open_direct_handle_string(v8_primitive::String::cast(
            Local::<Value>::deref(&raw const result) as *mut Data
        ));
        check!(is_sliced_string_heap_object(string.deref().base), c"IsSlicedString(*string)");
        check!(
            is_seq_string_heap_object(
                SlicedString::parent(
                    cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>(string.deref()).arrow()
                )
                .base
            ),
            c"IsSeqString(Cast<SlicedString>(*string)->parent())"
        );
        check_eq!(
            0,
            strcmp(
                c"cdefghijklmnopqrstuvwx".as_ptr(),
                rt::scoped(String::to_c_string(string.arrow().arrow().arrow(), std::ptr::null_mut::<usize>())).0.get()
            ),
            c"0 == strcmp(\"cdefghijklmnopqrstuvwx\", string->ToCString().get())"
        );
    }
}

pub static STRINGS_TEST_SLICE_FROM_SLICE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_slice_from_slice_test_test_info() {
    *STRINGS_TEST_SLICE_FROM_SLICE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestSliceFromSliceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SliceFromSlice".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1508,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1508,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1508,
            ),
            UniquePtrStringsTestSliceFromSliceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestSliceFromSliceTest>>(
                    TestFactoryImplVtable::<StringsTestSliceFromSliceTest>::new_strings_test_slice_from_slice_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestSliceFromSliceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_SLICE_FROM_SLICE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestSliceFromSliceTestVtable {
    pub destroy: unsafe fn(*mut StringsTestSliceFromSliceTest),
    pub delete: unsafe fn(*mut StringsTestSliceFromSliceTest),
    pub set_up: unsafe fn(*mut StringsTestSliceFromSliceTest),
    pub tear_down: unsafe fn(*mut StringsTestSliceFromSliceTest),
    pub test_body: unsafe fn(*mut StringsTestSliceFromSliceTest),
    pub setup: unsafe fn(*mut StringsTestSliceFromSliceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_SLICE_FROM_SLICE_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestSliceFromSliceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTestSliceFromSliceTestVtable {
            destroy: StringsTestSliceFromSliceTest::destroy,
            delete: |p0| unsafe {
                StringsTestSliceFromSliceTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringsTestSliceFromSliceTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTestOneByteArrayJoinTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl StringsUninitializedTestOneByteArrayJoinTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrArrayBufferAllocator,
            allocator = UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator())
        );
        rt::object!(create_params = CreateParams::construct());
        // Set heap limits.
        ResourceConstraints::set_max_young_generation_size_in_bytes(
            &raw mut (*create_params).constraints,
            (3 * MB) as usize,
        );
        ResourceConstraints::set_max_old_generation_size_in_bytes(
            &raw mut (*create_params).constraints,
            (7 * MB) as usize,
        );
        (*create_params).array_buffer_allocator = allocator.get();
        let isolate = Isolate::make(create_params);
        Isolate::enter(isolate);
        {
            // String s is made of 2^17 = 131072 'c' characters and a is an array
            // starting with 'bad', followed by 2^14 times the string s. That means the
            // total length of the concatenated strings is 2^31 + 3. So on 32bit systems
            // summing the lengths of the strings (as Smis) overflows and wraps.
            let _scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(try_catch = TryCatch::construct(isolate));
            check!(try_run_js(isolate, context, c"var two_14 = Math.pow(2, 14);var two_17 = Math.pow(2, 17);var s = Array(two_17 + 1).join('c');var a = ['bad'];for (var i = 1; i <= two_14; i++) a.push(s);a.join();".as_ptr()).is_empty(), c"TryRunJS(isolate, context, \"var two_14 = Math.pow(2, 14);\" \"var two_17 = Math.pow(2, 17);\" \"var s = Array(two_17 + 1).join('c');\" \"var a = ['bad'];\" \"for (var i = 1; i <= two_14; i++) a.push(s);\" \"a.join(\" \");\") .IsEmpty()");
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        }
        Isolate::exit(isolate);
        Isolate::dispose(isolate);
    }
}

pub static STRINGS_UNINITIALIZED_TEST_ONE_BYTE_ARRAY_JOIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_uninitialized_test_one_byte_array_join_test_test_info() {
    *STRINGS_UNINITIALIZED_TEST_ONE_BYTE_ARRAY_JOIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsUninitializedTestOneByteArrayJoinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OneByteArrayJoin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1535,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1535,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1535,
            ),
            UniquePtrStringsUninitializedTestOneByteArrayJoinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsUninitializedTestOneByteArrayJoinTest>>(TestFactoryImplVtable::<StringsUninitializedTestOneByteArrayJoinTest>::new_strings_uninitialized_test_one_byte_array_join_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsUninitializedTestOneByteArrayJoinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const STRINGS_UNINITIALIZED_TEST_ONE_BYTE_ARRAY_JOIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTestOneByteArrayJoinTestVtable {
    pub destroy: unsafe fn(*mut StringsUninitializedTestOneByteArrayJoinTest),
    pub delete: unsafe fn(*mut StringsUninitializedTestOneByteArrayJoinTest),
    pub set_up: unsafe fn(*mut StringsUninitializedTestOneByteArrayJoinTest),
    pub tear_down: unsafe fn(*mut StringsUninitializedTestOneByteArrayJoinTest),
    pub test_body: unsafe fn(*mut StringsUninitializedTestOneByteArrayJoinTest),
    pub setup: unsafe fn(*mut StringsUninitializedTestOneByteArrayJoinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_UNINITIALIZED_TEST_ONE_BYTE_ARRAY_JOIN_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsUninitializedTestOneByteArrayJoinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsUninitializedTestOneByteArrayJoinTestVtable {
        destroy: StringsUninitializedTestOneByteArrayJoinTest::destroy,
        delete: |p0| unsafe {
            StringsUninitializedTestOneByteArrayJoinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsUninitializedTestOneByteArrayJoinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static GLOBAL_USE_COUNTS: rt::Global<*mut i32> = rt::Global::new(std::ptr::null_mut::<i32>());

pub unsafe fn mock_use_counter_callback(isolate: *mut Isolate, feature: UseCounterFeature) {
    let p = (*GLOBAL_USE_COUNTS.p()).offset(feature as isize);
    *p = (*p).wrapping_add(1);
}

pub unsafe fn mock_use_counter_callback_plain(p0: *mut Isolate, p1: u32) {
    mock_use_counter_callback(p0, UseCounterFeature::use_counter_feature(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCountBreakIteratorTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestCountBreakIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
            [0; UseCounterFeature::UseCounterFeatureCount as usize];
        *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
        Isolate::set_use_counter_callback(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            Some(mock_use_counter_callback_plain),
        );
        check_eq!(0, use_counts[1], c"0 == use_counts[v8::Isolate::kBreakIterator]");
        let result = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"(function() {  if (!this.Intl) return 0;  var iterator = Intl.v8BreakIterator(['en']);  iterator.adoptText('Now is the time');  iterator.next();  return iterator.next();})();".as_ptr());
        check!(Value::is_number(Local::<Value>::arrow(&raw const result)), c"result->IsNumber()");
        let uses: i32 =
            if Int32::value(Local::<Int32>::arrow(&MaybeLocal::<Int32>::to_local_checked(&mut Value::to_int32(
                Local::<Value>::arrow(&raw const result),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )))) == 0
            {
                0
            } else {
                1
            };
        check_eq!(uses, use_counts[1], c"uses == use_counts[v8::Isolate::kBreakIterator]");
        // Make sure GC cleans up the break iterator, so we don't get a memory leak
        // reported by ASAN.
        Isolate::low_memory_notification(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        );
        *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
    }
}

pub static STRINGS_TEST_COUNT_BREAK_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_count_break_iterator_test_test_info() {
    *STRINGS_TEST_COUNT_BREAK_ITERATOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestCountBreakIteratorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CountBreakIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1584,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1584,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1584,
            ),
            UniquePtrStringsTestCountBreakIteratorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestCountBreakIteratorTest>>(TestFactoryImplVtable::<StringsTestCountBreakIteratorTest>::new_strings_test_count_break_iterator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestCountBreakIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_COUNT_BREAK_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCountBreakIteratorTestVtable {
    pub destroy: unsafe fn(*mut StringsTestCountBreakIteratorTest),
    pub delete: unsafe fn(*mut StringsTestCountBreakIteratorTest),
    pub set_up: unsafe fn(*mut StringsTestCountBreakIteratorTest),
    pub tear_down: unsafe fn(*mut StringsTestCountBreakIteratorTest),
    pub test_body: unsafe fn(*mut StringsTestCountBreakIteratorTest),
    pub setup: unsafe fn(*mut StringsTestCountBreakIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_COUNT_BREAK_ITERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestCountBreakIteratorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestCountBreakIteratorTestVtable {
        destroy: StringsTestCountBreakIteratorTest::destroy,
        delete: |p0| unsafe {
            StringsTestCountBreakIteratorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestCountBreakIteratorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringReplaceAtomTwoByteResultTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestStringReplaceAtomTwoByteResultTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let result = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var subject = 'one_byte~only~string~'; var replace = '\x80';            subject.replace(/~/g, replace);  ".as_ptr());
        check!(Value::is_string(Local::<Value>::arrow(&raw const result)), c"result->IsString()");
        let string = Utils::open_direct_handle_string(v8_primitive::String::cast(Local::<Value>::deref(
            &raw const result,
        ) as *mut Data));
        check!(
            String::is_two_byte_representation(string.arrow().arrow().arrow()),
            c"string->IsTwoByteRepresentation()"
        );
        let expected = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"one_byte\x80only\x80string\x80".as_ptr());
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<v8_primitive::String>::arrow(&raw const expected) as *const Value,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                result
            )),
            c"expected->Equals(v8_context(), result).FromJust()"
        );
    }
}

pub static STRINGS_TEST_STRING_REPLACE_ATOM_TWO_BYTE_RESULT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_string_replace_atom_two_byte_result_test_test_info() {
    *STRINGS_TEST_STRING_REPLACE_ATOM_TWO_BYTE_RESULT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestStringReplaceAtomTwoByteResultTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringReplaceAtomTwoByteResult".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1608,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1608,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1608,
            ),
            UniquePtrStringsTestStringReplaceAtomTwoByteResultTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestStringReplaceAtomTwoByteResultTest>>(TestFactoryImplVtable::<StringsTestStringReplaceAtomTwoByteResultTest>::new_strings_test_string_replace_atom_two_byte_result_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestStringReplaceAtomTwoByteResultTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_STRING_REPLACE_ATOM_TWO_BYTE_RESULT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringReplaceAtomTwoByteResultTestVtable {
    pub destroy: unsafe fn(*mut StringsTestStringReplaceAtomTwoByteResultTest),
    pub delete: unsafe fn(*mut StringsTestStringReplaceAtomTwoByteResultTest),
    pub set_up: unsafe fn(*mut StringsTestStringReplaceAtomTwoByteResultTest),
    pub tear_down: unsafe fn(*mut StringsTestStringReplaceAtomTwoByteResultTest),
    pub test_body: unsafe fn(*mut StringsTestStringReplaceAtomTwoByteResultTest),
    pub setup: unsafe fn(*mut StringsTestStringReplaceAtomTwoByteResultTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_STRING_REPLACE_ATOM_TWO_BYTE_RESULT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestStringReplaceAtomTwoByteResultTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestStringReplaceAtomTwoByteResultTestVtable {
        destroy: StringsTestStringReplaceAtomTwoByteResultTest::destroy,
        delete: |p0| unsafe {
            StringsTestStringReplaceAtomTwoByteResultTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestStringReplaceAtomTwoByteResultTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestIsAsciiTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestIsAsciiTest {
    pub unsafe fn test_body(this: *mut Self) {
        check!(String::is_ascii(std::ptr::null::<i8>(), 0), c"String::IsAscii(static_cast<char*>(nullptr), 0)");
        check!(
            String::is_one_byte(std::ptr::null::<u16>(), 0),
            c"String::IsOneByte(static_cast<base::uc16*>(nullptr), 0)"
        );
    }
}

pub static STRINGS_TEST_IS_ASCII_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_is_ascii_test_test_info() {
    *STRINGS_TEST_IS_ASCII_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestIsAsciiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsAscii".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1623,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1623,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1623,
            ),
            UniquePtrStringsTestIsAsciiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestIsAsciiTest>>(TestFactoryImplVtable::<
                    StringsTestIsAsciiTest,
                >::new_strings_test_is_ascii_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestIsAsciiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const STRINGS_TEST_IS_ASCII_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestIsAsciiTestVtable {
    pub destroy: unsafe fn(*mut StringsTestIsAsciiTest),
    pub delete: unsafe fn(*mut StringsTestIsAsciiTest),
    pub set_up: unsafe fn(*mut StringsTestIsAsciiTest),
    pub tear_down: unsafe fn(*mut StringsTestIsAsciiTest),
    pub test_body: unsafe fn(*mut StringsTestIsAsciiTest),
    pub setup: unsafe fn(*mut StringsTestIsAsciiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_IS_ASCII_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestIsAsciiTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTestIsAsciiTestVtable {
            destroy: StringsTestIsAsciiTest::destroy,
            delete: |p0| unsafe {
                StringsTestIsAsciiTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringsTestIsAsciiTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyResource {
    pub base: ExternalStringResource,
}

impl DummyResource {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalStringResource::new() };
        this.base.base.vptr = &raw const DUMMY_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExternalStringResource::destroy(this as *mut ExternalStringResource); }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { std::ptr::null::<u16>() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (1i32 << 30) as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyResourceVtable {
    pub destroy: unsafe fn(*mut DummyResource),
    pub delete: unsafe fn(*mut DummyResource),
    pub is_cacheable: unsafe fn(*const DummyResource) -> bool,
    pub unaccount: unsafe fn(*mut DummyResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const DummyResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const DummyResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut DummyResource),
    pub lock: unsafe fn(*const DummyResource),
    pub unlock: unsafe fn(*const DummyResource),
    pub data: unsafe fn(*const DummyResource) -> *const u16,
    pub length: unsafe fn(*const DummyResource) -> usize,
}

pub static DUMMY_RESOURCE_VTABLE: rt::Const<(rt::VTable<DummyResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DummyResourceVtable {
        destroy: DummyResource::destroy,
        delete: |p0| unsafe {
            DummyResource::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_cacheable: |p0| unsafe { ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase) },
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
        data: DummyResource::data,
        length: DummyResource::length,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyOneByteResource {
    pub base: ExternalOneByteStringResource,
}

impl DummyOneByteResource {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new() };
        this.base.base.vptr = &raw const DUMMY_ONE_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { std::ptr::null::<i8>() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (1i32 << 30) as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyOneByteResourceVtable {
    pub destroy: unsafe fn(*mut DummyOneByteResource),
    pub delete: unsafe fn(*mut DummyOneByteResource),
    pub is_cacheable: unsafe fn(*const DummyOneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut DummyOneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const DummyOneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const DummyOneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut DummyOneByteResource),
    pub lock: unsafe fn(*const DummyOneByteResource),
    pub unlock: unsafe fn(*const DummyOneByteResource),
    pub data: unsafe fn(*const DummyOneByteResource) -> *const i8,
    pub length: unsafe fn(*const DummyOneByteResource) -> usize,
}

pub static DUMMY_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<DummyOneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DummyOneByteResourceVtable {
            destroy: DummyOneByteResource::destroy,
            delete: |p0| unsafe {
                DummyOneByteResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: DummyOneByteResource::data,
            length: DummyOneByteResource::length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInvalidExternalStringTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestInvalidExternalStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let mut r = DummyOneByteResource::new();
            check!(
                Factory::new_external_string_from_one_byte(
                    isolate::Isolate::factory(isolate),
                    &raw mut r as *mut ExternalOneByteStringResource
                )
                .base
                .is_null(),
                c"isolate->factory()->NewExternalStringFromOneByte(&r).is_null()"
            );
            check!(isolate::Isolate::has_exception(isolate), c"isolate->has_exception()");
            isolate::Isolate::clear_exception(isolate);
        }
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let mut r = DummyResource::new();
            check!(
                Factory::new_external_string_from_two_byte(
                    isolate::Isolate::factory(isolate),
                    &raw mut r as *mut ExternalStringResource
                )
                .base
                .is_null(),
                c"isolate->factory()->NewExternalStringFromTwoByte(&r).is_null()"
            );
            check!(isolate::Isolate::has_exception(isolate), c"isolate->has_exception()");
            isolate::Isolate::clear_exception(isolate);
        }
    }
}

pub static STRINGS_TEST_INVALID_EXTERNAL_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_invalid_external_string_test_test_info() {
    *STRINGS_TEST_INVALID_EXTERNAL_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestInvalidExternalStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidExternalString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1709,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1709,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1709,
            ),
            UniquePtrStringsTestInvalidExternalStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestInvalidExternalStringTest>>(TestFactoryImplVtable::<StringsTestInvalidExternalStringTest>::new_strings_test_invalid_external_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestInvalidExternalStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_INVALID_EXTERNAL_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInvalidExternalStringTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInvalidExternalStringTest),
    pub delete: unsafe fn(*mut StringsTestInvalidExternalStringTest),
    pub set_up: unsafe fn(*mut StringsTestInvalidExternalStringTest),
    pub tear_down: unsafe fn(*mut StringsTestInvalidExternalStringTest),
    pub test_body: unsafe fn(*mut StringsTestInvalidExternalStringTest),
    pub setup: unsafe fn(*mut StringsTestInvalidExternalStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INVALID_EXTERNAL_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInvalidExternalStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestInvalidExternalStringTestVtable {
        destroy: StringsTestInvalidExternalStringTest::destroy,
        delete: |p0| unsafe {
            StringsTestInvalidExternalStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestInvalidExternalStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringOOMNewStringFromUtf8Test {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestStringOOMNewStringFromUtf8Test {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        const { assert!(String::MAX_LENGTH < MAX_INT as u32) };
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        let mut dummy = rt::room!(UniqueArray<i8>);
        <UniqueArray<i8>>::new_for_overwrite(&raw mut dummy, TEST_BODY_INVALID as usize);
        let _dummy = rt::guard(&raw mut dummy);
        rt::memset(
            <UniqueArray<i8>>::begin(&raw const dummy) as *mut rt::c_void,
            0i32,
            <UniqueArray<i8>>::size(&raw const dummy) * size_of::<i8>(),
        );
        rt::check!(
            Factory::new_string_from_utf8(
                isolate::Isolate::factory(isolate),
                basic_string_view::<i8, CharTraitsI8>::with_s(
                    <UniqueArray<i8>>::begin(&raw const dummy),
                    <UniqueArray<i8>>::size(&raw const dummy)
                ),
                AllocationType::Young
            )
            .base
            .is_null(),
            v8_fatal,
            c"isolate->factory()->NewStringFromUtf8({dummy.begin(), dummy.size()}).is_null()"
        );
        rt::memset(
            <UniqueArray<i8>>::begin(&raw const dummy) as *mut rt::c_void,
            0x20i32,
            <UniqueArray<i8>>::size(&raw const dummy) * size_of::<i8>(),
        );
        rt::check!(isolate::Isolate::has_exception(isolate), v8_fatal, c"isolate->has_exception()");
        isolate::Isolate::clear_exception(isolate);
    }
}

pub static STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_UTF8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_string_oom_new_string_from_utf8_test_test_info() {
    *STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_UTF8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestStringOOMNewStringFromUtf8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringOOMNewStringFromUtf8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1742,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1742,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1742,
            ),
            UniquePtrStringsTestStringOOMNewStringFromUtf8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestStringOOMNewStringFromUtf8Test>>(TestFactoryImplVtable::<StringsTestStringOOMNewStringFromUtf8Test>::new_strings_test_string_oom_new_string_from_utf8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_INVALID: i32 = (String::MAX_LENGTH + 1) as i32;

impl StringsTestStringOOMNewStringFromUtf8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_UTF8_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringOOMNewStringFromUtf8TestVtable {
    pub destroy: unsafe fn(*mut StringsTestStringOOMNewStringFromUtf8Test),
    pub delete: unsafe fn(*mut StringsTestStringOOMNewStringFromUtf8Test),
    pub set_up: unsafe fn(*mut StringsTestStringOOMNewStringFromUtf8Test),
    pub tear_down: unsafe fn(*mut StringsTestStringOOMNewStringFromUtf8Test),
    pub test_body: unsafe fn(*mut StringsTestStringOOMNewStringFromUtf8Test),
    pub setup: unsafe fn(*mut StringsTestStringOOMNewStringFromUtf8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_UTF8_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestStringOOMNewStringFromUtf8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestStringOOMNewStringFromUtf8TestVtable {
        destroy: StringsTestStringOOMNewStringFromUtf8Test::destroy,
        delete: |p0| unsafe {
            StringsTestStringOOMNewStringFromUtf8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestStringOOMNewStringFromUtf8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringOOMNewStringFromOneByteTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestStringOOMNewStringFromOneByteTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        const { assert!(String::MAX_LENGTH < MAX_INT as u32) };
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        let mut dummy = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::new_for_overwrite(
            &raw mut dummy,
            STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_ONE_BYTE_TEST_TEST_BODY_INVALID as usize,
        );
        let _dummy = rt::guard(&raw mut dummy);
        rt::memset(
            <UniqueArray<u8>>::begin(&raw const dummy) as *mut rt::c_void,
            0i32,
            <UniqueArray<u8>>::size(&raw const dummy) * size_of::<u8>(),
        );
        rt::check!(
            FactoryBase::<Factory>::new_string_from_one_byte(
                isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ConstVector::<u8>::with_data(
                    <UniqueArray<u8>>::begin(&raw const dummy),
                    <UniqueArray<u8>>::size(&raw const dummy)
                ),
                AllocationType::Young
            )
            .base
            .is_null(),
            v8_fatal,
            c"isolate->factory()->NewStringFromOneByte({dummy.begin(), dummy.size()}).is_null()"
        );
        rt::memset(
            <UniqueArray<u8>>::begin(&raw const dummy) as *mut rt::c_void,
            0x20i32,
            <UniqueArray<u8>>::size(&raw const dummy) * size_of::<u8>(),
        );
        rt::check!(isolate::Isolate::has_exception(isolate), v8_fatal, c"isolate->has_exception()");
        isolate::Isolate::clear_exception(isolate);
    }
}

pub static STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_ONE_BYTE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_string_oom_new_string_from_one_byte_test_test_info() {
    *STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_ONE_BYTE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestStringOOMNewStringFromOneByteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringOOMNewStringFromOneByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1743,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1743,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1743,
            ),
            UniquePtrStringsTestStringOOMNewStringFromOneByteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestStringOOMNewStringFromOneByteTest>>(TestFactoryImplVtable::<StringsTestStringOOMNewStringFromOneByteTest>::new_strings_test_string_oom_new_string_from_one_byte_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_ONE_BYTE_TEST_TEST_BODY_INVALID: i32 =
    (String::MAX_LENGTH + 1) as i32;

impl StringsTestStringOOMNewStringFromOneByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_ONE_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringOOMNewStringFromOneByteTestVtable {
    pub destroy: unsafe fn(*mut StringsTestStringOOMNewStringFromOneByteTest),
    pub delete: unsafe fn(*mut StringsTestStringOOMNewStringFromOneByteTest),
    pub set_up: unsafe fn(*mut StringsTestStringOOMNewStringFromOneByteTest),
    pub tear_down: unsafe fn(*mut StringsTestStringOOMNewStringFromOneByteTest),
    pub test_body: unsafe fn(*mut StringsTestStringOOMNewStringFromOneByteTest),
    pub setup: unsafe fn(*mut StringsTestStringOOMNewStringFromOneByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_STRING_OOM_NEW_STRING_FROM_ONE_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestStringOOMNewStringFromOneByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestStringOOMNewStringFromOneByteTestVtable {
        destroy: StringsTestStringOOMNewStringFromOneByteTest::destroy,
        delete: |p0| unsafe {
            StringsTestStringOOMNewStringFromOneByteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestStringOOMNewStringFromOneByteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestFormatMessageTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestFormatMessageTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        let arg0 = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"arg0".as_ptr(),
            AllocationType::Young,
        ));
        let arg1 = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"arg1".as_ptr(),
            AllocationType::Young,
        ));
        let arg2 = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"arg2".as_ptr(),
            AllocationType::Young,
        ));
        let result = DirectHandle::<String>::from_handle(
            MessageFormatter::try_format(
                isolate,
                MessageTemplate::PropertyNotFunction,
                vector_of_initializer_list::<DirectHandle<String>>(initializer_list::<DirectHandle<String>> {
                    __begin: &[arg0, arg1, arg2] as *const [DirectHandle<String>; 3] as *const DirectHandle<String>,
                    __size: 3,
                }),
            )
            .to_handle_checked(),
        );
        let expected = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"'arg0' returned for property 'arg1' of object 'arg2' is not a function".as_ptr(),
            AllocationType::Young,
        ));
        check!(String::equals_isolate(isolate, result, expected), c"String::Equals(isolate, result, expected)");
    }
}

pub static STRINGS_TEST_FORMAT_MESSAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_format_message_test_test_info() {
    *STRINGS_TEST_FORMAT_MESSAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestFormatMessageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FormatMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1747,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1747,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1747,
            ),
            UniquePtrStringsTestFormatMessageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestFormatMessageTest>>(
                    TestFactoryImplVtable::<StringsTestFormatMessageTest>::new_strings_test_format_message_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestFormatMessageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_FORMAT_MESSAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestFormatMessageTestVtable {
    pub destroy: unsafe fn(*mut StringsTestFormatMessageTest),
    pub delete: unsafe fn(*mut StringsTestFormatMessageTest),
    pub set_up: unsafe fn(*mut StringsTestFormatMessageTest),
    pub tear_down: unsafe fn(*mut StringsTestFormatMessageTest),
    pub test_body: unsafe fn(*mut StringsTestFormatMessageTest),
    pub setup: unsafe fn(*mut StringsTestFormatMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_FORMAT_MESSAGE_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestFormatMessageTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTestFormatMessageTestVtable {
            destroy: StringsTestFormatMessageTest::destroy,
            delete: |p0| unsafe {
                StringsTestFormatMessageTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringsTestFormatMessageTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestRegress609831Test {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestRegress609831Test {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let result = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"String.fromCharCode(32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32)".as_ptr());
            check!(
                is_seq_one_byte_string(
                    Utils::open_direct_handle_data(Local::<Value>::deref(&raw const result) as *const Data)
                        .deref_object()
                ),
                c"IsSeqOneByteString(*v8::Utils::OpenDirectHandle(*result))"
            );
        }
        {
            let _scope = rt::scoped(handles::HandleScope::new(isolate));
            let result = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"String.fromCharCode(432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432, 432)".as_ptr());
            check!(
                is_seq_two_byte_string(
                    Utils::open_direct_handle_data(Local::<Value>::deref(&raw const result) as *const Data)
                        .deref_object()
                ),
                c"IsSeqTwoByteString(*v8::Utils::OpenDirectHandle(*result))"
            );
        }
    }
}

pub static STRINGS_TEST_REGRESS609831_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_regress609831_test_test_info() {
    *STRINGS_TEST_REGRESS609831_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestRegress609831Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress609831".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1766,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1766,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1766,
            ),
            UniquePtrStringsTestRegress609831Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestRegress609831Test>>(
                    TestFactoryImplVtable::<StringsTestRegress609831Test>::new_strings_test_regress609831_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestRegress609831Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_REGRESS609831_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestRegress609831TestVtable {
    pub destroy: unsafe fn(*mut StringsTestRegress609831Test),
    pub delete: unsafe fn(*mut StringsTestRegress609831Test),
    pub set_up: unsafe fn(*mut StringsTestRegress609831Test),
    pub tear_down: unsafe fn(*mut StringsTestRegress609831Test),
    pub test_body: unsafe fn(*mut StringsTestRegress609831Test),
    pub setup: unsafe fn(*mut StringsTestRegress609831Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_REGRESS609831_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestRegress609831TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTestRegress609831TestVtable {
            destroy: StringsTestRegress609831Test::destroy,
            delete: |p0| unsafe {
                StringsTestRegress609831Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringsTestRegress609831Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestExternalStringIndexOfTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestExternalStringIndexOfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let raw_string: *const i8 = c"abcdefghijklmnopqrstuvwxyz".as_ptr();
        let string =
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_external_one_byte(
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                ),
                rt::new_at(
                    rt::operator_new(size_of::<StaticOneByteResource>()) as *mut StaticOneByteResource,
                    StaticOneByteResource::new(raw_string),
                ) as *mut ExternalOneByteStringResource,
            ));
        let global = Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::v8_context(
            this as *const WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        )));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&raw const global),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"external".as_ptr(),
            )),
            Local::<Value>::from_local(string),
        ));
        let mut source: [i8; 22] = const { rt::chars(b"external.indexOf('%')") };
        let mut i: usize = 0;
        while i < rt::strlen(raw_string) {
            source[18] = *raw_string.add(i);
            let result_position = i as i32;
            check_eq!(
                result_position,
                Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                    Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::run_js(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        &raw mut source as *const i8
                    )),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::v8_context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    )
                )),
                c"result_position == RunJS(source)->Int32Value(v8_context()).FromJust()"
            );
            i += 1;
        }
        check_eq!(-1, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"external.indexOf('abcdefghijklmnopqrstuvwxyz%%%%%%')".as_ptr())), WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::v8_context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>))), c"-1 == RunJS(\"external.indexOf('abcdefghijklmnopqrstuvwxyz%%%%%%')\") ->Int32Value(v8_context()) .FromJust()");
        check_eq!(
            1,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::run_js(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"external.indexOf('', 1)".as_ptr()
                )),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )),
            c"1 == RunJS(\"external.indexOf('', 1)\")->Int32Value(v8_context()).FromJust()"
        );
        check_eq!(
            -1,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::run_js(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"external.indexOf('a', 1)".as_ptr()
                )),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )),
            c"-1 == RunJS(\"external.indexOf('a', 1)\")->Int32Value(v8_context()).FromJust()"
        );
        check_eq!(
            -1,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::run_js(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"external.indexOf('$')".as_ptr()
                )),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )
            )),
            c"-1 == RunJS(\"external.indexOf('$')\")->Int32Value(v8_context()).FromJust()"
        );
    }
}

pub static STRINGS_TEST_EXTERNAL_STRING_INDEX_OF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_external_string_index_of_test_test_info() {
    *STRINGS_TEST_EXTERNAL_STRING_INDEX_OF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestExternalStringIndexOfTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExternalStringIndexOf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1786,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1786,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1786,
            ),
            UniquePtrStringsTestExternalStringIndexOfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestExternalStringIndexOfTest>>(TestFactoryImplVtable::<StringsTestExternalStringIndexOfTest>::new_strings_test_external_string_index_of_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestExternalStringIndexOfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_EXTERNAL_STRING_INDEX_OF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestExternalStringIndexOfTestVtable {
    pub destroy: unsafe fn(*mut StringsTestExternalStringIndexOfTest),
    pub delete: unsafe fn(*mut StringsTestExternalStringIndexOfTest),
    pub set_up: unsafe fn(*mut StringsTestExternalStringIndexOfTest),
    pub tear_down: unsafe fn(*mut StringsTestExternalStringIndexOfTest),
    pub test_body: unsafe fn(*mut StringsTestExternalStringIndexOfTest),
    pub setup: unsafe fn(*mut StringsTestExternalStringIndexOfTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_EXTERNAL_STRING_INDEX_OF_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestExternalStringIndexOfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestExternalStringIndexOfTestVtable {
        destroy: StringsTestExternalStringIndexOfTest::destroy,
        delete: |p0| unsafe {
            StringsTestExternalStringIndexOfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestExternalStringIndexOfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexData {
    pub string: *const i8,
    pub is_array_index: bool,
    pub array_index: u32,
    pub is_integer_index: bool,
    pub integer_index: usize,
}

pub unsafe fn test_string(isolate: *mut isolate::Isolate, data: *const IndexData) {
    let s = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        (*data).string,
        AllocationType::Young,
    ));
    if (*data).is_array_index {
        let mut index: u32 = 0;
        check!(String::as_array_index(s.arrow().arrow().arrow(), &raw mut index), c"s->AsArrayIndex(&index)");
        check_eq_2!((*data).array_index, index, c"data.array_index == index");
    }
    if (*data).is_integer_index {
        let mut index: usize = 0;
        check!(String::as_integer_index(s.arrow().arrow().arrow(), &raw mut index), c"s->AsIntegerIndex(&index)");
        check_eq_3!((*data).integer_index, index, c"data.integer_index == index");
        check!(
            Name::is_integer_index(Name::ensure_raw_hash(s.arrow().arrow().arrow() as *mut Name)),
            c"String::IsIntegerIndex(s->EnsureRawHash())"
        );
        check!(Name::has_hash_code(s.arrow().arrow().arrow() as *const Name), c"s->HasHashCode()");
    }
    if !Name::has_hash_code(s.arrow().arrow().arrow() as *const Name) {
        Name::ensure_hash(s.arrow().arrow().arrow() as *mut Name);
    }
    check!(Name::has_hash_code(s.arrow().arrow().arrow() as *const Name), c"s->HasHashCode()");
    if !(*data).is_integer_index {
        check!(
            Name::is_hash(Name::raw_hash_field(s.arrow().arrow().arrow() as *const Name)),
            c"String::IsHash(s->raw_hash_field())"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestHashArrayIndexStringsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestHashArrayIndexStringsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let seed = HashSeed::from_isolate(isolate);
        // value
        // length
        let _cmp = cmp_eq_impl_3(
            BitFieldU32_2_30::decode_u32_3::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(
                StringHasher::make_array_index_hash_with_seed(0, 1, seed),
            ),
            Name::hash(
                FactoryBase::<Factory>::zero_string::<isolate::Isolate>(
                    isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *const Name,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"Name::HashBits::decode(StringHasher::MakeArrayIndexHash( 0 , 1 , seed)) == isolate->factory()->zero_string()->hash()");
        // value
        // length
        let _cmp = cmp_eq_impl_3(
            BitFieldU32_2_30::decode_u32_3::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(
                StringHasher::make_array_index_hash_with_seed(1, 1, seed),
            ),
            Name::hash(
                FactoryBase::<Factory>::one_string::<isolate::Isolate>(
                    isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *const Name,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"Name::HashBits::decode(StringHasher::MakeArrayIndexHash( 1 , 1 , seed)) == isolate->factory()->one_string()->hash()");
        check_eq_2!(0, StringHasher::decode_array_index_from_hash_field_with_seed(Name::raw_hash_field(FactoryBase::<Factory>::zero_string::<isolate::Isolate>(isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>).arrow().arrow() as *const Name), seed), c"0u == StringHasher::DecodeArrayIndexFromHashField( isolate->factory()->zero_string()->raw_hash_field(), seed)");
        check_eq_2!(1, StringHasher::decode_array_index_from_hash_field_with_seed(Name::raw_hash_field(FactoryBase::<Factory>::one_string::<isolate::Isolate>(isolate::Isolate::factory(isolate) as *mut FactoryBase<Factory>).arrow().arrow() as *const Name), seed), c"1u == StringHasher::DecodeArrayIndexFromHashField( isolate->factory()->one_string()->raw_hash_field(), seed)");
        // Valid length but not index.
        let mut tests: [IndexData; 16] = [
            IndexData {
                string: rt::EMPTY.as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
            IndexData {
                string: c"123no".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
            IndexData {
                string: c"12345".as_ptr(),
                is_array_index: true,
                array_index: 12345,
                is_integer_index: true,
                integer_index: 12345,
            },
            IndexData {
                string: c"12345678".as_ptr(),
                is_array_index: true,
                array_index: 12345678,
                is_integer_index: true,
                integer_index: 12345678,
            },
            IndexData {
                string: c"1000000".as_ptr(),
                is_array_index: true,
                array_index: 1000000,
                is_integer_index: true,
                integer_index: 1000000,
            },
            IndexData {
                string: c"9999999".as_ptr(),
                is_array_index: true,
                array_index: 9999999,
                is_integer_index: true,
                integer_index: 9999999,
            },
            IndexData {
                string: c"10000000".as_ptr(),
                is_array_index: true,
                array_index: 10000000,
                is_integer_index: true,
                integer_index: 10000000,
            },
            /* max cached index */
            IndexData {
                string: c"16777215".as_ptr(),
                is_array_index: true,
                array_index: 16777215,
                is_integer_index: true,
                integer_index: 16777215,
            },
            IndexData {
                string: c"99999999".as_ptr(),
                is_array_index: true,
                array_index: 99999999,
                is_integer_index: true,
                integer_index: 99999999,
            },
            IndexData {
                string: c"4294967294".as_ptr(),
                is_array_index: true,
                array_index: 0xfffffffe,
                is_integer_index: true,
                integer_index: 0xfffffffe,
            },
            IndexData {
                string: c"4294967295".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: true,
                integer_index: 4294967295,
            },
            IndexData {
                string: c"4294967296".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: true,
                integer_index: 4294967296,
            },
            IndexData {
                string: c"9007199254740991".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: true,
                integer_index: 0x1fffffffffffff,
            },
            IndexData {
                string: c"9007199254740992".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
            IndexData {
                string: c"18446744073709551615".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
            IndexData {
                string: c"18446744073709551616".as_ptr(),
                is_array_index: false,
                array_index: 0,
                is_integer_index: false,
                integer_index: 0,
            },
        ];
        let mut i: i32 = 0;
        let n = arraysize_2!(tests);
        while i < n {
            test_string(isolate, (&raw mut tests as *mut IndexData).offset(i as isize));
            i += 1;
        }
    }
}

pub static STRINGS_TEST_HASH_ARRAY_INDEX_STRINGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_hash_array_index_strings_test_test_info() {
    *STRINGS_TEST_HASH_ARRAY_INDEX_STRINGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestHashArrayIndexStringsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HashArrayIndexStrings".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1850,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1850,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1850,
            ),
            UniquePtrStringsTestHashArrayIndexStringsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestHashArrayIndexStringsTest>>(TestFactoryImplVtable::<StringsTestHashArrayIndexStringsTest>::new_strings_test_hash_array_index_strings_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestHashArrayIndexStringsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_HASH_ARRAY_INDEX_STRINGS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestHashArrayIndexStringsTestVtable {
    pub destroy: unsafe fn(*mut StringsTestHashArrayIndexStringsTest),
    pub delete: unsafe fn(*mut StringsTestHashArrayIndexStringsTest),
    pub set_up: unsafe fn(*mut StringsTestHashArrayIndexStringsTest),
    pub tear_down: unsafe fn(*mut StringsTestHashArrayIndexStringsTest),
    pub test_body: unsafe fn(*mut StringsTestHashArrayIndexStringsTest),
    pub setup: unsafe fn(*mut StringsTestHashArrayIndexStringsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_HASH_ARRAY_INDEX_STRINGS_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestHashArrayIndexStringsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestHashArrayIndexStringsTestVtable {
        destroy: StringsTestHashArrayIndexStringsTest::destroy,
        delete: |p0| unsafe {
            StringsTestHashArrayIndexStringsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestHashArrayIndexStringsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestArrayIndexHashRoundTripTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestArrayIndexHashRoundTripTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let seed = HashSeed::from_isolate(isolate);
        let max_value: u32 = (1 << Name::ARRAY_INDEX_VALUE_BITS) - 1;
        let mut value: u32 = 0;
        while value <= max_value {
            let length: u32 = if value == 0 { 1 } else { rt::f64_to_u32(log10(value)).wrapping_add(1) };
            let raw_hash_field = StringHasher::make_array_index_hash_with_seed(value, length, seed);
            let decoded = StringHasher::decode_array_index_from_hash_field_with_seed(raw_hash_field, seed);
            check_eq_2!(value, decoded, c"value == decoded");
            value += 1;
        }
    }
}

pub static STRINGS_TEST_ARRAY_INDEX_HASH_ROUND_TRIP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_array_index_hash_round_trip_test_test_info() {
    *STRINGS_TEST_ARRAY_INDEX_HASH_ROUND_TRIP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestArrayIndexHashRoundTripTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ArrayIndexHashRoundTrip".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1896,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1896,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1896,
            ),
            UniquePtrStringsTestArrayIndexHashRoundTripTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestArrayIndexHashRoundTripTest>>(TestFactoryImplVtable::<StringsTestArrayIndexHashRoundTripTest>::new_strings_test_array_index_hash_round_trip_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestArrayIndexHashRoundTripTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_ARRAY_INDEX_HASH_ROUND_TRIP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestArrayIndexHashRoundTripTestVtable {
    pub destroy: unsafe fn(*mut StringsTestArrayIndexHashRoundTripTest),
    pub delete: unsafe fn(*mut StringsTestArrayIndexHashRoundTripTest),
    pub set_up: unsafe fn(*mut StringsTestArrayIndexHashRoundTripTest),
    pub tear_down: unsafe fn(*mut StringsTestArrayIndexHashRoundTripTest),
    pub test_body: unsafe fn(*mut StringsTestArrayIndexHashRoundTripTest),
    pub setup: unsafe fn(*mut StringsTestArrayIndexHashRoundTripTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_ARRAY_INDEX_HASH_ROUND_TRIP_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestArrayIndexHashRoundTripTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestArrayIndexHashRoundTripTestVtable {
        destroy: StringsTestArrayIndexHashRoundTripTest::destroy,
        delete: |p0| unsafe {
            StringsTestArrayIndexHashRoundTripTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestArrayIndexHashRoundTripTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringEqualsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestStringEqualsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        let foo_str = v8_primitive::String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            rt::literal(b"foo\0"),
            NewStringType::Normal,
        );
        let bar_str = v8_primitive::String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            rt::literal(b"bar\0"),
            NewStringType::Normal,
        );
        let foo_str2 = v8_primitive::String::new_from_utf8_literal_with_type::<4, 4>(
            isolate,
            rt::literal(b"foo\0"),
            NewStringType::Normal,
        );
        let two_byte_source = ascii_to_two_byte_string(c"foo".as_ptr());
        let foo_two_byte_str = MaybeLocal::<v8_primitive::String>::to_local_checked(
            &mut v8_primitive::String::new_from_two_byte(isolate, two_byte_source, NewStringType::Normal, -1),
        );
        delete_array::<u16>(two_byte_source);
        check!(
            v8_primitive::String::string_equals(Local::<v8_primitive::String>::arrow(&raw const foo_str), foo_str),
            c"foo_str->StringEquals(foo_str)"
        );
        check!(
            !v8_primitive::String::string_equals(Local::<v8_primitive::String>::arrow(&raw const foo_str), bar_str),
            c"!foo_str->StringEquals(bar_str)"
        );
        check!(
            v8_primitive::String::string_equals(Local::<v8_primitive::String>::arrow(&raw const foo_str), foo_str2),
            c"foo_str->StringEquals(foo_str2)"
        );
        check!(
            v8_primitive::String::string_equals(
                Local::<v8_primitive::String>::arrow(&raw const foo_str),
                foo_two_byte_str
            ),
            c"foo_str->StringEquals(foo_two_byte_str)"
        );
        check!(
            !v8_primitive::String::string_equals(Local::<v8_primitive::String>::arrow(&raw const bar_str), foo_str2),
            c"!bar_str->StringEquals(foo_str2)"
        );
    }
}

pub static STRINGS_TEST_STRING_EQUALS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_string_equals_test_test_info() {
    *STRINGS_TEST_STRING_EQUALS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestStringEqualsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StringEquals".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1913,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1913,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1913,
            ),
            UniquePtrStringsTestStringEqualsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestStringEqualsTest>>(
                    TestFactoryImplVtable::<StringsTestStringEqualsTest>::new_strings_test_string_equals_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestStringEqualsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_STRING_EQUALS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestStringEqualsTestVtable {
    pub destroy: unsafe fn(*mut StringsTestStringEqualsTest),
    pub delete: unsafe fn(*mut StringsTestStringEqualsTest),
    pub set_up: unsafe fn(*mut StringsTestStringEqualsTest),
    pub tear_down: unsafe fn(*mut StringsTestStringEqualsTest),
    pub test_body: unsafe fn(*mut StringsTestStringEqualsTest),
    pub setup: unsafe fn(*mut StringsTestStringEqualsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_STRING_EQUALS_TEST_VTABLE: rt::Const<(rt::VTable<StringsTestStringEqualsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringsTestStringEqualsTestVtable {
            destroy: StringsTestStringEqualsTest::destroy,
            delete: |p0| unsafe {
                StringsTestStringEqualsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: StringsTestStringEqualsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Show that it is possible to internalize an external string without a copy, as
/// long as it is not uncached.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestInternalizeExternalStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        // Create the string.
        let raw_string: *const i8 = c"external".as_ptr();
        let resource = rt::new_at(
            rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
            OneByteResource::new(str_dup(raw_string), rt::strlen(raw_string)),
        );
        let string = DirectHandle::<String>::from_handle(
            Factory::new_external_string_from_one_byte(factory, resource as *mut ExternalOneByteStringResource)
                .to_handle_checked(),
        );
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        // Check it is not uncached.
        let external = cast::<DirectHandle<String>, DirectHandle<ExternalString>, ExternalString, String>(string);
        check!(!ExternalString::is_uncached(external.arrow().arrow().arrow()), c"!external->is_uncached()");
        // Internalize successfully, without a copy.
        let internal = Factory::internalize_string_direct_handle::<ExternalString>(factory, external);
        check!(is_internalized_string_heap_object(string.deref().base), c"IsInternalizedString(*string)");
        check!(string.equals(internal), c"string.equals(internal)");
    }
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_test_internalize_external_string_test_test_info() {
    *STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestInternalizeExternalStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizeExternalString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1949,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1949,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1949,
            ),
            UniquePtrStringsTestInternalizeExternalStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestInternalizeExternalStringTest>>(TestFactoryImplVtable::<StringsTestInternalizeExternalStringTest>::new_strings_test_internalize_external_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestInternalizeExternalStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Show that it is possible to internalize an external string without a copy, as
        // long as it is not uncached.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInternalizeExternalStringTest),
    pub delete: unsafe fn(*mut StringsTestInternalizeExternalStringTest),
    pub set_up: unsafe fn(*mut StringsTestInternalizeExternalStringTest),
    pub tear_down: unsafe fn(*mut StringsTestInternalizeExternalStringTest),
    pub test_body: unsafe fn(*mut StringsTestInternalizeExternalStringTest),
    pub setup: unsafe fn(*mut StringsTestInternalizeExternalStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInternalizeExternalStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestInternalizeExternalStringTestVtable {
        destroy: StringsTestInternalizeExternalStringTest::destroy,
        delete: |p0| unsafe {
            StringsTestInternalizeExternalStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestInternalizeExternalStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Show that it is possible to internalize an external string without a copy, as
/// long as it is not uncached. Two byte version with genuine non-Latin-1
/// content; the 2-byte representation is preserved through internalization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringTwoByteTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestInternalizeExternalStringTwoByteTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        // Build the buffer explicitly rather than via a u"..." literal: the
        // first code unit is a non-Latin-1 character (U+4E2D) so the content
        // stays 2-byte and the test exercises the in-place external -> internalized
        // path (otherwise internalization canonicalizes to a 1-byte copy; see
        // InternalizeExternalStringTwoByteOneByteContent below). MSVC has had
        // bugs parsing UCN escapes inside char16_t literals, so we sidestep that
        // entirely.
        let data = new_array::<u16>(TEST_BODY_LENGTH);
        *data.add(0) = 0x4E2D;
        *data.add(1) = b'x' as u16;
        *data.add(2) = b't' as u16;
        *data.add(3) = b'e' as u16;
        *data.add(4) = b'r' as u16;
        *data.add(5) = b'n' as u16;
        *data.add(6) = b'a' as u16;
        *data.add(7) = b'l' as u16;
        let resource =
            rt::new_at(rt::operator_new(size_of::<Resource>()) as *mut Resource, Resource::new(data, TEST_BODY_LENGTH));
        let string = DirectHandle::<String>::from_handle(
            Factory::new_external_string_from_two_byte(factory, resource as *mut ExternalStringResource)
                .to_handle_checked(),
        );
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        // Check it is not uncached.
        let external = cast::<DirectHandle<String>, DirectHandle<ExternalString>, ExternalString, String>(string);
        check!(!ExternalString::is_uncached(external.arrow().arrow().arrow()), c"!external->is_uncached()");
        // Internalize successfully, without a copy.
        let internal = Factory::internalize_string_direct_handle::<ExternalString>(factory, external);
        check!(is_internalized_string_heap_object(string.deref().base), c"IsInternalizedString(*string)");
        check!(string.equals(internal), c"string.equals(internal)");
    }
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_internalize_external_string_two_byte_test_test_info() {
    *STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestInternalizeExternalStringTwoByteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizeExternalStringTwoByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1974,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1974,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                1974,
            ),
            UniquePtrStringsTestInternalizeExternalStringTwoByteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestInternalizeExternalStringTwoByteTest>>(TestFactoryImplVtable::<StringsTestInternalizeExternalStringTwoByteTest>::new_strings_test_internalize_external_string_two_byte_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Build the buffer explicitly rather than via a u"..." literal: the
/// first code unit is a non-Latin-1 character (U+4E2D) so the content
/// stays 2-byte and the test exercises the in-place external -> internalized
/// path (otherwise internalization canonicalizes to a 1-byte copy; see
/// InternalizeExternalStringTwoByteOneByteContent below). MSVC has had
/// bugs parsing UCN escapes inside char16_t literals, so we sidestep that
/// entirely.
pub const TEST_BODY_LENGTH: usize = 8;

impl StringsTestInternalizeExternalStringTwoByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Show that it is possible to internalize an external string without a copy, as
        // long as it is not uncached. Two byte version with genuine non-Latin-1
        // content; the 2-byte representation is preserved through internalization.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringTwoByteTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteTest),
    pub delete: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteTest),
    pub set_up: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteTest),
    pub tear_down: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteTest),
    pub test_body: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteTest),
    pub setup: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInternalizeExternalStringTwoByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestInternalizeExternalStringTwoByteTestVtable {
        destroy: StringsTestInternalizeExternalStringTwoByteTest::destroy,
        delete: |p0| unsafe {
            StringsTestInternalizeExternalStringTwoByteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestInternalizeExternalStringTwoByteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// An external 2-byte string whose content fits in one byte is canonicalized
/// to a SeqOneByteString during internalization; identity is NOT preserved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringTwoByteOneByteContentTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestInternalizeExternalStringTwoByteOneByteContentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let raw_string: *const i8 = c"external".as_ptr();
        let resource = rt::new_at(
            rt::operator_new(size_of::<Resource>()) as *mut Resource,
            Resource::new(ascii_to_two_byte_string(raw_string), rt::strlen(raw_string)),
        );
        let string = DirectHandle::<String>::from_handle(
            Factory::new_external_string_from_two_byte(factory, resource as *mut ExternalStringResource)
                .to_handle_checked(),
        );
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        check!(
            String::is_two_byte_representation(string.arrow().arrow().arrow()),
            c"string->IsTwoByteRepresentation()"
        );
        let external = cast::<DirectHandle<String>, DirectHandle<ExternalString>, ExternalString, String>(string);
        check!(!ExternalString::is_uncached(external.arrow().arrow().arrow()), c"!external->is_uncached()");
        let internal = Factory::internalize_string_direct_handle::<ExternalString>(factory, external);
        check!(is_internalized_string_heap_object(internal.deref().base), c"IsInternalizedString(*internal)");
        check!(
            String::is_one_byte_representation(internal.arrow().arrow().arrow()),
            c"internal->IsOneByteRepresentation()"
        );
        check!(!string.equals(internal), c"!string.equals(internal)");
        // The original external string is left untouched (no in-place transition).
        check!(!is_internalized_string_heap_object(string.deref().base), c"!IsInternalizedString(*string)");
    }
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_ONE_BYTE_CONTENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_internalize_external_string_two_byte_one_byte_content_test_test_info() {
    *STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_ONE_BYTE_CONTENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestInternalizeExternalStringTwoByteOneByteContentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizeExternalStringTwoByteOneByteContent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2012,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2012,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2012,
            ),
            UniquePtrStringsTestInternalizeExternalStringTwoByteOneByteContentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestInternalizeExternalStringTwoByteOneByteContentTest>>(TestFactoryImplVtable::<StringsTestInternalizeExternalStringTwoByteOneByteContentTest>::new_strings_test_internalize_external_string_two_byte_one_byte_content_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestInternalizeExternalStringTwoByteOneByteContentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_ONE_BYTE_CONTENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // An external 2-byte string whose content fits in one byte is canonicalized
        // to a SeqOneByteString during internalization; identity is NOT preserved.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringTwoByteOneByteContentTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteOneByteContentTest),
    pub delete: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteOneByteContentTest),
    pub set_up: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteOneByteContentTest),
    pub tear_down: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteOneByteContentTest),
    pub test_body: unsafe fn(*mut StringsTestInternalizeExternalStringTwoByteOneByteContentTest),
    pub setup: unsafe fn(
        *mut StringsTestInternalizeExternalStringTwoByteOneByteContentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_TWO_BYTE_ONE_BYTE_CONTENT_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInternalizeExternalStringTwoByteOneByteContentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestInternalizeExternalStringTwoByteOneByteContentTestVtable {
        destroy: StringsTestInternalizeExternalStringTwoByteOneByteContentTest::destroy,
        delete: |p0| unsafe {
            StringsTestInternalizeExternalStringTwoByteOneByteContentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestInternalizeExternalStringTwoByteOneByteContentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalOneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: *const i8,
    pub length: usize,
}

impl UncachedExternalOneByteResource {
    #[inline]
    pub unsafe fn new(data: *const i8) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data, length: rt::strlen(data) };
        this.base.base.vptr = &raw const UNCACHED_EXTERNAL_ONE_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const UNCACHED_EXTERNAL_ONE_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        delete_array_const::<i8>((*this).data);
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }

    #[inline]
    pub unsafe fn is_cacheable(this: *const Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalOneByteResourceVtable {
    pub destroy: unsafe fn(*mut UncachedExternalOneByteResource),
    pub delete: unsafe fn(*mut UncachedExternalOneByteResource),
    pub is_cacheable: unsafe fn(*const UncachedExternalOneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut UncachedExternalOneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const UncachedExternalOneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const UncachedExternalOneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut UncachedExternalOneByteResource),
    pub lock: unsafe fn(*const UncachedExternalOneByteResource),
    pub unlock: unsafe fn(*const UncachedExternalOneByteResource),
    pub data: unsafe fn(*const UncachedExternalOneByteResource) -> *const i8,
    pub length: unsafe fn(*const UncachedExternalOneByteResource) -> usize,
}

pub static UNCACHED_EXTERNAL_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<UncachedExternalOneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UncachedExternalOneByteResourceVtable {
            destroy: UncachedExternalOneByteResource::destroy,
            delete: |p0| unsafe {
                UncachedExternalOneByteResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: UncachedExternalOneByteResource::is_cacheable,
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: UncachedExternalOneByteResource::data,
            length: UncachedExternalOneByteResource::length,
        },
    },));

/// Show that we can internalize an external uncached string, by creating a copy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringUncachedWithCopyTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestInternalizeExternalStringUncachedWithCopyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        // Create the string.
        let raw_string: *const i8 = c"external".as_ptr();
        let resource = rt::new_at(
            rt::operator_new(size_of::<UncachedExternalOneByteResource>()) as *mut UncachedExternalOneByteResource,
            UncachedExternalOneByteResource::new(str_dup(raw_string)),
        );
        let string =
            Factory::new_external_string_from_one_byte(factory, resource as *mut ExternalOneByteStringResource)
                .to_handle_checked();
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        // Check it is uncached.
        let external = cast::<Handle<String>, Handle<ExternalString>, ExternalString, String>(string);
        check!(ExternalString::is_uncached(external.arrow().arrow()), c"external->is_uncached()");
        // Internalize successfully, with a copy.
        let internal =
            DirectHandle::<String>::from_handle(Factory::internalize_string_external_string(factory, external));
        check!(!is_internalized_string_heap_object(external.deref().base), c"!IsInternalizedString(*external)");
        check!(is_internalized_string_heap_object(internal.deref().base), c"IsInternalizedString(*internal)");
    }
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_internalize_external_string_uncached_with_copy_test_test_info() {
    *STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestInternalizeExternalStringUncachedWithCopyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizeExternalStringUncachedWithCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2053,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2053,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2053,
            ),
            UniquePtrStringsTestInternalizeExternalStringUncachedWithCopyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestInternalizeExternalStringUncachedWithCopyTest>>(TestFactoryImplVtable::<StringsTestInternalizeExternalStringUncachedWithCopyTest>::new_strings_test_internalize_external_string_uncached_with_copy_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestInternalizeExternalStringUncachedWithCopyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Show that we can internalize an external uncached string, by creating a copy.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringUncachedWithCopyTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTest),
    pub delete: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTest),
    pub set_up: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTest),
    pub tear_down: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTest),
    pub test_body: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTest),
    pub setup:
        unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInternalizeExternalStringUncachedWithCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestInternalizeExternalStringUncachedWithCopyTestVtable {
        destroy: StringsTestInternalizeExternalStringUncachedWithCopyTest::destroy,
        delete: |p0| unsafe {
            StringsTestInternalizeExternalStringUncachedWithCopyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestInternalizeExternalStringUncachedWithCopyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalResource {
    pub base: ExternalStringResource,
    pub data: *const u16,
    pub length: usize,
}

impl UncachedExternalResource {
    #[inline]
    pub unsafe fn new(data: *const u16) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), data, length: 0 };
        this.base.base.vptr = &raw const UNCACHED_EXTERNAL_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        while *data.add(this.length) != 0 {
            this.length = this.length.wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const UNCACHED_EXTERNAL_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
        delete_array_const::<u16>((*this).data);
        ExternalStringResource::destroy(this as *mut ExternalStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }

    #[inline]
    pub unsafe fn is_cacheable(this: *const Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalResourceVtable {
    pub destroy: unsafe fn(*mut UncachedExternalResource),
    pub delete: unsafe fn(*mut UncachedExternalResource),
    pub is_cacheable: unsafe fn(*const UncachedExternalResource) -> bool,
    pub unaccount: unsafe fn(*mut UncachedExternalResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const UncachedExternalResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const UncachedExternalResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut UncachedExternalResource),
    pub lock: unsafe fn(*const UncachedExternalResource),
    pub unlock: unsafe fn(*const UncachedExternalResource),
    pub data: unsafe fn(*const UncachedExternalResource) -> *const u16,
    pub length: unsafe fn(*const UncachedExternalResource) -> usize,
}

pub static UNCACHED_EXTERNAL_RESOURCE_VTABLE: rt::Const<(rt::VTable<UncachedExternalResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UncachedExternalResourceVtable {
            destroy: UncachedExternalResource::destroy,
            delete: |p0| unsafe {
                UncachedExternalResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: UncachedExternalResource::is_cacheable,
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: UncachedExternalResource::data,
            length: UncachedExternalResource::length,
        },
    },));

/// Show that we can internalize an external uncached string, by creating a copy.
/// Two byte version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        // Create the string.
        let raw_string: *const i8 = c"external".as_ptr();
        let resource = rt::new_at(
            rt::operator_new(size_of::<UncachedExternalResource>()) as *mut UncachedExternalResource,
            UncachedExternalResource::new(ascii_to_two_byte_string(raw_string)),
        );
        let string = Factory::new_external_string_from_two_byte(factory, resource as *mut ExternalStringResource)
            .to_handle_checked();
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        // Check it is uncached.
        let external = cast::<Handle<String>, Handle<ExternalString>, ExternalString, String>(string);
        check!(ExternalString::is_uncached(external.arrow().arrow()), c"external->is_uncached()");
        // Internalize successfully, with a copy.
        check!(!is_internalized_string_heap_object(external.deref().base), c"!IsInternalizedString(*external)");
        let internal =
            DirectHandle::<String>::from_handle(Factory::internalize_string_external_string(factory, external));
        check!(!is_internalized_string_heap_object(external.deref().base), c"!IsInternalizedString(*external)");
        check!(is_internalized_string_heap_object(internal.deref().base), c"IsInternalizedString(*internal)");
    }
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TWO_BYTE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_strings_test_internalize_external_string_uncached_with_copy_two_byte_test_test_info() {
    *STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TWO_BYTE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalizeExternalStringUncachedWithCopyTwoByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2095,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2095,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2095,
            ),
            UniquePtrStringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest>>(TestFactoryImplVtable::<StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest>::new_strings_test_internalize_external_string_uncached_with_copy_two_byte_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TWO_BYTE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Show that we can internalize an external uncached string, by creating a copy.
        // Two byte version.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTestVtable {
    pub destroy: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest),
    pub delete: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest),
    pub set_up: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest),
    pub tear_down: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest),
    pub test_body: unsafe fn(*mut StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest),
    pub setup: unsafe fn(
        *mut StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_INTERNALIZE_EXTERNAL_STRING_UNCACHED_WITH_COPY_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTestVtable {
        destroy: StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest::destroy,
        delete: |p0| unsafe {
            StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestInternalizeExternalStringUncachedWithCopyTwoByteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Show that we cache the data pointer for internal, external and uncached
/// strings with cacheable resources through make_external. One byte version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCheckCachedDataInternalExternalUncachedStringTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestCheckCachedDataInternalExternalUncachedStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        // The string needs to be large enough to be externalizable in-place
        // (>= sizeof(UncachedExternalString)), but too small for a cached
        // ExternalString (< sizeof(ExternalString)).
        let raw_small: *const i8 = c"smol".as_ptr();
        let string = DirectHandle::<String>::from_handle(Factory::internalize_string_string(
            factory,
            FactoryBase::<Factory>::new_string_from_ascii_checked(
                factory as *mut FactoryBase<Factory>,
                raw_small,
                AllocationType::Young,
            ),
        ));
        let resource = rt::new_at(
            rt::operator_new(size_of::<OneByteResource>()) as *mut OneByteResource,
            OneByteResource::new(str_dup(raw_small), rt::strlen(raw_small)),
        );
        // Check it is external, internalized, and uncached with a cacheable resource.
        String::make_external_external_one_byte_string_resource(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), string, resource as *mut ExternalOneByteStringResource);
        check!(
            String::is_one_byte_representation(string.arrow().arrow().arrow()),
            c"string->IsOneByteRepresentation()"
        );
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        check!(is_internalized_string_heap_object(string.deref().base), c"IsInternalizedString(*string)");
        // Check that the external string is uncached, its resource is cacheable, and
        // that we indeed cached it.
        let external_string =
            cast::<DirectHandle<String>, DirectHandle<ExternalOneByteString>, ExternalOneByteString, String>(string);
        check!(
            ExternalString::is_uncached(external_string.arrow().arrow().arrow() as *const ExternalString),
            c"external_string->is_uncached()"
        );
        let object = ExternalOneByteString::resource(external_string.arrow().arrow().arrow())
            as *const ExternalStringResourceBase;
        rt::check!(
            ((**(object as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(object),
            v8_fatal,
            c"external_string->resource()->IsCacheable()"
        );
        check_not_null!(
            ExternalOneByteStringResource::cached_data(ExternalOneByteString::resource(
                external_string.arrow().arrow().arrow()
            )),
            c"(external_string->resource()->cached_data()) != nullptr"
        );
        let _cmp = cmp_eq_impl_5::<i8>(
            ExternalOneByteStringResource::cached_data(ExternalOneByteString::resource(
                external_string.arrow().arrow().arrow(),
            )),
            {
                let object_2 = ExternalOneByteString::resource(external_string.arrow().arrow().arrow());
                ((**(object_2 as *const *const ExternalOneByteStringResourceVtable)).data)(object_2)
            },
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"external_string->resource()->cached_data() == external_string->resource()->data()"
        );
    }
}

pub static STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_strings_test_check_cached_data_internal_external_uncached_string_test_test_info() {
    *STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestCheckCachedDataInternalExternalUncachedStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckCachedDataInternalExternalUncachedString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2120,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2120,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2120,
            ),
            UniquePtrStringsTestCheckCachedDataInternalExternalUncachedStringTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<StringsTestCheckCachedDataInternalExternalUncachedStringTest>,
                >(TestFactoryImplVtable::<
                    StringsTestCheckCachedDataInternalExternalUncachedStringTest,
                >::new_strings_test_check_cached_data_internal_external_uncached_string_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestCheckCachedDataInternalExternalUncachedStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Show that we cache the data pointer for internal, external and uncached
        // strings with cacheable resources through make_external. One byte version.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCheckCachedDataInternalExternalUncachedStringTestVtable {
    pub destroy: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTest),
    pub delete: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTest),
    pub set_up: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTest),
    pub tear_down: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTest),
    pub test_body: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTest),
    pub setup: unsafe fn(
        *mut StringsTestCheckCachedDataInternalExternalUncachedStringTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestCheckCachedDataInternalExternalUncachedStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestCheckCachedDataInternalExternalUncachedStringTestVtable {
        destroy: StringsTestCheckCachedDataInternalExternalUncachedStringTest::destroy,
        delete: |p0| unsafe {
            StringsTestCheckCachedDataInternalExternalUncachedStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestCheckCachedDataInternalExternalUncachedStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Show that we cache the data pointer for internal, external and uncached
/// strings with cacheable resources through make_external. Two byte version.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = isolate::Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        // The string needs to be large enough to be externalizable in-place
        // (>= sizeof(UncachedExternalString)), but too small for a cached
        // ExternalString (< sizeof(ExternalString)).
        let raw_small: *const u16 = (const { &rt::utf16::<3>("🤓") }).as_ptr();
        let mut len: usize = 0;
        let two_byte = ascii_to_two_byte_string_u16(raw_small, &raw mut len) as *const u16;
        let string = DirectHandle::<String>::from_handle(Factory::internalize_string_string(
            factory,
            Factory::new_string_from_two_byte(
                factory,
                vector_of_with_size::<*const u16, ConstVector<u16>>(two_byte, len),
                AllocationType::Young,
            )
            .to_handle_checked(),
        ));
        let resource =
            rt::new_at(rt::operator_new(size_of::<Resource>()) as *mut Resource, Resource::new(two_byte, len));
        // Check it is external, internalized, and uncached with a cacheable resource.
        String::make_external(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), string, resource as *mut ExternalStringResource);
        check!(
            String::is_two_byte_representation(string.arrow().arrow().arrow()),
            c"string->IsTwoByteRepresentation()"
        );
        check!(is_external_string_heap_object(string.deref().base), c"IsExternalString(*string)");
        check!(is_internalized_string_heap_object(string.deref().base), c"IsInternalizedString(*string)");
        // Check that the external string is uncached, its resource is cacheable, and
        // that we indeed cached it.
        let external_string =
            cast::<DirectHandle<String>, DirectHandle<ExternalTwoByteString>, ExternalTwoByteString, String>(string);
        check!(
            ExternalString::is_uncached(external_string.arrow().arrow().arrow() as *const ExternalString),
            c"external_string->is_uncached()"
        );
        let object = ExternalTwoByteString::resource(external_string.arrow().arrow().arrow())
            as *const ExternalStringResourceBase;
        rt::check!(
            ((**(object as *const *const ExternalStringResourceBaseVtable)).is_cacheable)(object),
            v8_fatal,
            c"external_string->resource()->IsCacheable()"
        );
        check_not_null!(
            ExternalStringResource::cached_data(ExternalTwoByteString::resource(
                external_string.arrow().arrow().arrow()
            )),
            c"(external_string->resource()->cached_data()) != nullptr"
        );
        let _cmp = cmp_eq_impl_5::<u16>(
            ExternalStringResource::cached_data(ExternalTwoByteString::resource(
                external_string.arrow().arrow().arrow(),
            )),
            {
                let object_2 = ExternalTwoByteString::resource(external_string.arrow().arrow().arrow());
                ((**(object_2 as *const *const ExternalStringResourceVtable)).data)(object_2)
            },
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"external_string->resource()->cached_data() == external_string->resource()->data()"
        );
    }
}

pub static STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TWO_BYTE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_strings_test_check_cached_data_internal_external_uncached_string_two_byte_test_test_info() {
    *STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TWO_BYTE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckCachedDataInternalExternalUncachedStringTwoByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2153,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2153,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2153,
            ),
            UniquePtrStringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest>>(TestFactoryImplVtable::<StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest>::new_strings_test_check_cached_data_internal_external_uncached_string_two_byte_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TWO_BYTE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Show that we cache the data pointer for internal, external and uncached
        // strings with cacheable resources through make_external. Two byte version.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTestVtable {
    pub destroy: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest),
    pub delete: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest),
    pub set_up: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest),
    pub tear_down: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest),
    pub test_body: unsafe fn(*mut StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest),
    pub setup: unsafe fn(
        *mut StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_TEST_CHECK_CACHED_DATA_INTERNAL_EXTERNAL_UNCACHED_STRING_TWO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTestVtable {
        destroy: StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest::destroy,
        delete: |p0| unsafe {
            StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsTestCheckCachedDataInternalExternalUncachedStringTwoByteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This tag value has been picked arbitrarily between 0 and
        // V8_EXTERNAL_POINTER_TAG_COUNT.
        rt::object!(m = Mutex::construct());
        rt::object!(cv = ConditionVariable::construct());
        rt::object!(worker_thread = TestBodyWorkerThread::construct(m, cv));
        check!(Thread::start(worker_thread as *mut Thread), c"worker_thread.Start()");
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(m));
            if !TestBodyWorkerThread::did_enter_loop(worker_thread) {
                ConditionVariable::wait(cv, m);
            }
        }
        TestBodyWorkerThread::terminate_execution(worker_thread);
        Thread::join(worker_thread as *mut Thread);
    }
}

pub static STRINGS_UNINITIALIZED_TEST_CHECK_INTL_SEGMENT_ITERATOR_TERMINATE_EXECUTION_INTERRUPT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strings_uninitialized_test_check_intl_segment_iterator_terminate_execution_interrupt_test_test_info()
 {
    *STRINGS_UNINITIALIZED_TEST_CHECK_INTL_SEGMENT_ITERATOR_TERMINATE_EXECUTION_INTERRUPT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StringsUninitializedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckIntlSegmentIteratorTerminateExecutionInterrupt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2187,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2187,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/strings/strings-unittest.cc".as_ptr(),
                2187,
            ),
            UniquePtrStringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest,
                    >::new_strings_uninitialized_test_check_intl_segment_iterator_terminate_execution_interrupt_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyWorkerThread {
    pub base: SandboxableThread,
    pub did_enter_loop: bool,
    pub isolate: *mut Isolate,
    pub m: *mut Mutex,
    pub cv: *mut ConditionVariable,
}

impl TestBodyWorkerThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SandboxableThread::destroy(this as *mut SandboxableThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, m: *mut Mutex, cv: *mut ConditionVariable) {
        SandboxableThread::construct(
            this as *mut SandboxableThread,
            &ThreadOptions::with_name(c"WorkerThread".as_ptr(), 0),
        );
        (*this).base.base.vptr = &raw const TEST_BODY_WORKER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).did_enter_loop = false;
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        (*this).m = m;
        (*this).cv = cv;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(
            UniquePtrArrayBufferAllocator,
            allocator = UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator())
        );
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = allocator.get();
        (*this).isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
            let global = ObjectTemplate::make((*this).isolate, Local::<FunctionTemplate>::new());
            let wrapper =
                Local::<Value>::from_local_external(External::make((*this).isolate, this as *mut rt::c_void, 23));
            Template::set_isolate(
                Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
                (*this).isolate,
                c"notifyCV".as_ptr(),
                Local::<Data>::from_local_function_template(FunctionTemplate::make(
                    (*this).isolate,
                    Some(Self::notify_callback),
                    Local::<Data>::from_local_value(wrapper),
                    Local::<Signature>::new(),
                    0,
                    ConstructorBehavior::Throw,
                    SideEffectType::HasNoSideEffect,
                    std::ptr::null::<CFunction>(),
                    0,
                    0,
                    0,
                )),
                NONE,
            );
            let context = Context::make(
                (*this).isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::from_local(global),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            rt::object!(try_catch = TryCatch::construct((*this).isolate));
            let result = try_run_js((*this).isolate, context, c"const kSize = 4 * 1024 * 1024;\nconst baseText = 'Super big, super bad, itty bitty teeny weeny mellow yellow stringy wingy. ';\nlet text = baseText.repeat(((kSize / baseText.length) + 1) | 0);\nlet iter = new Intl.Segmenter('en', { granularity: 'word' }).segment(text);\nnotifyCV(); /* Signal CV that we are ready for interrupt */\nArray.from(iter)\n".as_ptr());
            check!(result.is_empty(), c"result.IsEmpty()");
            check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
        }
        Isolate::dispose((*this).isolate);
    }

    #[inline]
    pub unsafe fn terminate_execution(this: *mut Self) { Isolate::terminate_execution((*this).isolate); }

    #[inline]
    pub unsafe fn notify_cv(this: *mut Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new((*this).m));
        ConditionVariable::notify_one((*this).cv);
    }

    #[inline]
    pub unsafe fn did_enter_loop(this: *const Self) -> bool { (*this).did_enter_loop }

    #[inline]
    pub unsafe fn unwrap(value: Local<Value>) -> *mut Self {
        check!(Value::is_external(Local::<Value>::arrow(&raw const value)), c"value->IsExternal()");
        External::value(Local::<External>::arrow(&value.as_external()), 23) as *mut Self
    }

    #[inline]
    pub unsafe fn notify_callback(args: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap(FunctionCallbackInfo::<Value>::data_v2(args).as_value());
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::from_mutex((*self_).m));
            (*self_).did_enter_loop = true;
        }
        Self::notify_cv(self_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyWorkerThreadVtable {
    pub destroy: unsafe fn(*mut TestBodyWorkerThread),
    pub delete: unsafe fn(*mut TestBodyWorkerThread),
    pub run: unsafe fn(*mut TestBodyWorkerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut TestBodyWorkerThread),
    pub dispatch: unsafe fn(*mut TestBodyWorkerThread),
}

impl rt::Destroy for TestBodyWorkerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestBodyWorkerThread) { TestBodyWorkerThread::destroy(this) }
}

pub static TEST_BODY_WORKER_THREAD_VTABLE: rt::Const<(rt::VTable<TestBodyWorkerThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestBodyWorkerThreadVtable {
            destroy: TestBodyWorkerThread::destroy,
            delete: |p0| unsafe {
                TestBodyWorkerThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: TestBodyWorkerThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const STRINGS_UNINITIALIZED_TEST_CHECK_INTL_SEGMENT_ITERATOR_TERMINATE_EXECUTION_INTERRUPT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTestVtable {
    pub destroy: unsafe fn(*mut StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest),
    pub delete: unsafe fn(*mut StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest),
    pub set_up: unsafe fn(*mut StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest),
    pub tear_down: unsafe fn(*mut StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest),
    pub test_body: unsafe fn(*mut StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest),
    pub setup: unsafe fn(
        *mut StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRINGS_UNINITIALIZED_TEST_CHECK_INTL_SEGMENT_ITERATOR_TERMINATE_EXECUTION_INTERRUPT_TEST_VTABLE: rt::Const<
    (rt::VTable<StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTestVtable {
        destroy: StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest::destroy,
        delete: |p0| unsafe {
            StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StringsUninitializedTestCheckIntlSegmentIteratorTerminateExecutionInterruptTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
