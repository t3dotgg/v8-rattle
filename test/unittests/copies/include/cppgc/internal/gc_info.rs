// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::gc_info::{GCInfo, GCInfoTableSection, GCInfoTrait, GC_INFO_MANAGED_GLOBAL_WRAPPABLE};
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
use rt::{Place as _, Ptr, Text as _};

impl GCInfoTrait<Cloner> {
    #[inline(always)]
    pub unsafe fn index_weak_persistent() -> u16 { GCInfoTableSection::index(GC_INFO_CLONER_2.p()) }

    #[inline(always)]
    pub unsafe fn index_cross_thread_persistent() -> u16 { GCInfoTableSection::index(GC_INFO_CLONER_3.p()) }

    #[inline(always)]
    pub unsafe fn index_weak_cross_thread_persistent() -> u16 { GCInfoTableSection::index(GC_INFO_CLONER_4.p()) }
}

pub static GC_INFO_LARGE_NORMAL_OBJECT: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 4);

pub static GC_INFO_MOVABLE_SAMPLED_G_CED: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 8);

pub static GC_INFO_MOVABLE_SAMPLED_HOLDER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 9);

pub static GC_INFO_ALIGNED_CUSTOM_PADDING: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 10);

pub static GC_INFO_ALLOCATING_FINALIZER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 11);

pub static GC_INFO_BASE_WITH_VIRTUAL_DESTRUCTOR: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 12);

pub static GC_INFO_BASIC_TYPE: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 13);

pub static GC_INFO_CALLBACK_IN_CTOR: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 14);

pub static GC_INFO_CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 15);

pub static GC_INFO_CHECK_OBJECT_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 16);

pub static GC_INFO_CHILD: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 18);

pub static GC_INFO_CHILD_2: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 17);

pub static GC_INFO_CHILD_OF_BASE_WITH_VIRTUAL_DESTRUCTOR: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 19);

pub static GC_INFO_CLASS_WITH_NAME: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 20);

pub static GC_INFO_CLONER: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 21);

pub static GC_INFO_CLONER_2: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 22);

pub static GC_INFO_CLONER_3: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 23);

pub static GC_INFO_CLONER_4: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 24);

pub static GC_INFO_COMPACTABLE_G_CED: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 25);

pub static GC_INFO_COMPACTABLE_G_CED_2: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 26);

pub static GC_INFO_COMPACTABLE_HOLDER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 27);

pub static GC_INFO_COMPACTABLE_HOLDER_2: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 28);

pub static GC_INFO_COMPACTABLE_HOLDER_3: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 29);

pub static GC_INFO_CONCURRENTLY_TRACEABLE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 30);

pub static GC_INFO_CUSTOM_G_CED1: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 31);

pub static GC_INFO_CUSTOM_G_CED2: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 32);

pub static GC_INFO_CUSTOM_G_CED_FINAL1: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 33);

pub static GC_INFO_CUSTOM_G_CED_FINAL2: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 34);

pub static GC_INFO_CUSTOM_G_CED_WITH_DOUBLE_WORD_ALIGNMENT: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 35);

pub static GC_INFO_CUSTOM_PADDING: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 36);

pub static GC_INFO_DEFAULT_COMPACTABLE_G_CED: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 37);

pub static GC_INFO_DERIVED_G_CED: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 38);

pub static GC_INFO_DERIVED_G_CED_2: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 39);

pub static GC_INFO_DESTRUCTION_COUNTER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 40);

pub static GC_INFO_DOUBLE_WORD_ALIGNED: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 41);

pub static GC_INFO_DYNAMICALLY_SIZED: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 42);

pub static GC_INFO_DYNAMICALLY_SIZED_OBJECT: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 43);

pub static GC_INFO_EPHEMERON_HOLDER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 44);

pub static GC_INFO_EPHEMERON_HOLDER_FOR_KEY_WITH_CALLBACK: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 45);

pub static GC_INFO_EPHEMERON_HOLDER_WITH_MIXINS: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 46);

pub static GC_INFO_EXPECT_ATOMIC_PAUSE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 47);

pub static GC_INFO_LARGE_FINALIZABLE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 48);

pub static GC_INFO_NORMAL_FINALIZABLE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 49);

pub static GC_INFO_FOO: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 50);

pub static GC_INFO_GC_IN_DESTRUCTOR: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 51);

pub static GC_INFO_G_CED: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 52);

pub static GC_INFO_G_CED_2: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 54);

pub static GC_INFO_G_CED_3: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 53);

pub static GC_INFO_G_CED_4: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 57);

pub static GC_INFO_G_CED_5: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 56);

pub static GC_INFO_G_CED_6: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 55);

pub static GC_INFO_G_CED_7: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 59);

pub static GC_INFO_G_CED_8: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 58);

pub static GC_INFO_G_CED_9: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 60);

pub static GC_INFO_G_CED_10: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 61);

pub static GC_INFO_G_CED_11: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 62);

pub static GC_INFO_G_CED_12: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 63);

pub static GC_INFO_G_CED_13: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 65);

pub static GC_INFO_G_CED_14: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 64);

pub static GC_INFO_G_CED_15: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 66);

pub static GC_INFO_G_CED_16: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 69);

pub static GC_INFO_G_CED_17: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 68);

pub static GC_INFO_G_CED_18: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 67);

pub static GC_INFO_G_CED_19: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 70);

pub static GC_INFO_G_CED_20: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 72);

pub static GC_INFO_G_CED_21: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 71);

pub static GC_INFO_G_CED_22: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 89);

pub static GC_INFO_G_CED_23: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 75);

pub static GC_INFO_G_CED_24: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 73);

pub static GC_INFO_G_CED_25: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 87);

pub static GC_INFO_G_CED_26: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 77);

pub static GC_INFO_G_CED_27: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 79);

pub static GC_INFO_G_CED_28: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 85);

pub static GC_INFO_G_CED_29: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 76);

pub static GC_INFO_G_CED_30: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 88);

pub static GC_INFO_G_CED_31: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 81);

pub static GC_INFO_G_CED_32: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 83);

pub static GC_INFO_G_CED_33: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 84);

pub static GC_INFO_G_CED_34: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 80);

pub static GC_INFO_G_CED_35: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 86);

pub static GC_INFO_G_CED_36: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 82);

pub static GC_INFO_G_CED_37: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 74);

pub static GC_INFO_G_CED_38: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 78);

pub static GC_INFO_G_CED_EXPECT_SWEEPING_ON_OWNING_THREAD: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 90);

pub static GC_INFO_CONCURRENTLY_TRACEABLE_G_CED_HOLDER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 91);

pub static GC_INFO_G_CED_G_CED_HOLDER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 92);

pub static GC_INFO_G_CED_WITH_CALLBACK_G_CED_HOLDER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 93);

pub static GC_INFO_MIXIN: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 94);

pub static GC_INFO_NOT_CONCURRENTLY_TRACEABLE_G_CED_HOLDER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 95);

pub static GC_INFO_G_CED_MIXIN_APPLICATION: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 96);

pub static GC_INFO_G_CED_WITH_CALLBACK: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 98);

pub static GC_INFO_G_CED_WITH_CALLBACK_2: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 97);

pub static GC_INFO_G_CED_WITH_CALLBACK_3: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 99);

pub static GC_INFO_G_CED_WITH_CALLBACK_AND_CHILD: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 100);

pub static GC_INFO_G_CED_WITH_COMPOSITE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 101);

pub static GC_INFO_G_CED_WITH_COMPOSITE_WITH_VTABLE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 102);

pub static GC_INFO_G_CED_WITH_CONST_WEAK_MEMBER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 103);

pub static GC_INFO_G_CED_WITH_CUSTOM_WEAK_CALLBACK: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 105);

pub static GC_INFO_G_CED_WITH_CUSTOM_WEAK_CALLBACK_2: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 104);

pub static GC_INFO_G_CED_WITH_DESTRUCTOR: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 106);

pub static GC_INFO_G_CED_WITH_FINALIZER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 107);

pub static GC_INFO_G_CED_WITH_IN_CONSTRUCTION_CALLBACK: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 108);

pub static GC_INFO_G_CED_WITH_IN_CONSTRUCTION_CALLBACK_WITH_MEMBER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 109);

pub static GC_INFO_LARGE_G_CED_WITH_INLINED_ARRAY: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 110);

pub static GC_INFO_SMALL_G_CED_WITH_INLINED_ARRAY: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 111);

pub static GC_INFO_G_CED_WITH_INLINED_ARRAY: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 112);

pub static GC_INFO_G_CED_WITH_MEMBERS: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 113);

pub static GC_INFO_G_CED_WITH_MIXIN: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 118);

pub static GC_INFO_G_CED_WITH_MIXIN_2: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 114);

pub static GC_INFO_G_CED_WITH_MIXIN_3: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 115);

pub static GC_INFO_G_CED_WITH_MIXIN_4: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 119);

pub static GC_INFO_G_CED_WITH_MIXIN_5: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 120);

pub static GC_INFO_G_CED_WITH_MIXIN_6: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 117);

pub static GC_INFO_G_CED_WITH_MIXIN_WITH_IN_CONSTRUCTION_CALLBACK: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 121);

pub static GC_INFO_G_CED_WITH_MIXIN_WITH_POST_CONSTRUCTION_CALLBACK: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 122);

pub static GC_INFO_G_CED_WITH_MIXINS: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 123);

pub static GC_INFO_G_CED_WITH_MULTIPLE_COMPOSITE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 124);

pub static GC_INFO_G_CED_WITH_MULTIPLE_COMPOSITE_UNINITIALIZED_VTABLE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 125);

pub static GC_INFO_G_CED_WITH_MULTIPLE_MEMBER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 126);

pub static GC_INFO_G_CED_WITH_MULTIPLE_MEMBER_2: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 127);

pub static GC_INFO_G_CED_WITH_POST_CONSTRUCTION_CALLBACK: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 128);

pub static GC_INFO_HEAP_ALLOCATED_ARRAY: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 129);

pub static GC_INFO_G_CED_WITH_CALLBACK_AND_CHILD_HOLDER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 130);

pub static GC_INFO_HOLDER: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 133);

pub static GC_INFO_HOLDER_2: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 132);

pub static GC_INFO_IN_CONSTRUCTION_WITH_YOUNG_REF: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 134);

pub static GC_INFO_IN_CONSTRUCTION_WITH_YOUNG_REF_2: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 135);

pub static GC_INFO_KEY_WITH_CALLBACK: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 136);

pub static GC_INFO_LARGE_DOUBLE_WORD_ALIGNED: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 137);

pub static GC_INFO_LARGE_OBJECT_CHECKING_PAYLOAD_FOR_ZERO_MEMORY: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 139);

pub static GC_INFO_LARGE_OBJECT_GC_DURING_CTOR: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 140);

pub static GC_INFO_LARGE_SAMPLED_OBJECT: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 141);

pub static GC_INFO_LINKED_NODE: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 142);

pub static GC_INFO_MIXIN_INSTANCE_WITHOUT_TRACE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 143);

pub static GC_INFO_MUTATING_PREFINALIZER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 144);

pub static GC_INFO_NESTED_IN_CONSTRUCTION_WITH_YOUNG_REF: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 145);

pub static GC_INFO_NO_NAME: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 146);

pub static GC_INFO_LARGE_NON_FINALIZABLE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 147);

pub static GC_INFO_NORMAL_NON_FINALIZABLE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 148);

pub static GC_INFO_NON_TRACEABLE_G_CED: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 149);

pub static GC_INFO_NOT_COMPACTABLE_G_CED: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 150);

pub static GC_INFO_NOT_CONCURRENTLY_TRACEABLE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 151);

pub static GC_INFO_OBJECT_WITH_EPHEMERON_PAIR: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 152);

pub static GC_INFO_OTHER_BASIC_TYPE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 153);

pub static GC_INFO_OTHER_NO_NAME: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 154);

pub static GC_INFO_PARENT_WITH_MIXIN_POINTER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 155);

pub static GC_INFO_POINTS_BACK: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 156);

pub static GC_INFO_REGULAR_G_CED: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 157);

pub static GC_INFO_SAMPLED_OBJECT: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 158);

pub static GC_INFO_LARGE_SIMPLE_G_CED: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 159);

pub static GC_INFO_SIMPLE_G_CED: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 160);

pub static GC_INFO_SMALL_SIMPLE_G_CED: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 161);

pub static GC_INFO_SIMPLE_OBJECT: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 162);

pub static GC_INFO_SUB_CLASS: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 163);

pub static GC_INFO_SUB_DATA: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 164);

pub static GC_INFO_SUPER_CLASS: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 165);

pub static GC_INFO_TRACE_COUNTER: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 167);

pub static GC_INFO_TRACEABLE_G_CED: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 168);

pub static GC_INFO_WEAK_TABLE_BACKING: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 169);

pub static GC_INFO_WEAK_TABLE_HOLDER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 170);

pub static GC_INFO_G_CED_INHERITED: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 171);

pub static GC_INFO_CONSOLE_IMPL: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 172);

pub static GC_INFO_BASE_WITHOUT_NAME: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 174);

pub static GC_INFO_EXTERNAL_DATA: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 175);

pub static GC_INFO_EXTERNAL_DATA_WITH_JS_REF: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 176);

pub static GC_INFO_G_CED_39: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 178);

pub static GC_INFO_G_CED_40: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 177);

pub static GC_INFO_G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 180);

pub static GC_INFO_G_CED_WITH_DYNAMIC_NAME: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 181);

pub static GC_INFO_G_CED_WITH_HEAP_REF: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 182);

pub static GC_INFO_G_CED_WITH_JS_REF: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 183);

pub static GC_INFO_G_CED_WITH_TRACED_REFERENCE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 184);

pub static GC_INFO_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 185);

pub static GC_INFO_RESET_REFERENCE_IN_DESTRUCTOR_OBJECT: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 186);

pub static GC_INFO_RESETTING_PRE_FINALIZER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 187);

pub static GC_INFO_WRAPPABLE: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 188);

pub static GC_INFO_WRAPPABLE_2: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 189);

pub static GC_INFO_WRAPPED_CONTEXT: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 190);

pub static GC_INFO_WRAPPED_DATA: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 191);

pub static GC_INFO_WRAPPED_WITH_CONSERVATIVE_GC_IN_CTOR: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 192);

pub static GC_INFO_COMPACTABLE_G_CED_3: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 193);

pub static GC_INFO_COMPACTABLE_HOLDER_4: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 194);

pub static GC_INFO_EPHEMERON_CONTAINER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 198);

pub static GC_INFO_EPHEMERON_CONTAINER_BACKING: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 199);

pub static GC_INFO_EPHEMERON_KEY: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 200);

pub static GC_INFO_EPHEMERON_VALUE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 201);

pub static GC_INFO_G_CED_WITH_WEAK_MEMBER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 203);

pub static GC_INFO_DUMMY_WRAPPABLE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 205);
