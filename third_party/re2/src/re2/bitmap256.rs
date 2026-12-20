// Copyright 2016 The RE2 Authors.  All Rights Reserved.
// Copyright 2023 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/bitmap256.cc, third_party/re2/src/re2/bitmap256.h

impl Bitmap256 {
    /// Finds the next non-zero bit with index >= c.
    /// Returns -1 if no such bit exists.
    pub unsafe fn FindNextSetBit(this: *const Self, c: i32) -> i32 {
        // Check the word that contains the bit. Mask out any lower bits.
        let mut i = c / 64;
        let word =
            *(&raw const (*this).words_ as *const usize).offset(i as isize) & (!0usize).wrapping_shl((c % 64) as u32);
        if word != 0 {
            return i.wrapping_mul(64).wrapping_add(Self::FindLSBSet(word));
        }
        // Check any following words.
        i = i.wrapping_add(1);
        'case: {
            'case2: {
                'case3: {
                    match i {
                        1 => {}
                        2 => break 'case3,
                        3 => break 'case2,
                        _ => break 'case,
                    }
                    if (*this).words_[1] != 0 {
                        return (1i32 * 64).wrapping_add(Self::FindLSBSet((*this).words_[1]));
                    }
                }
                if (*this).words_[2] != 0 {
                    return (2i32 * 64).wrapping_add(Self::FindLSBSet((*this).words_[2]));
                }
            }
            if (*this).words_[3] != 0 {
                return (3i32 * 64).wrapping_add(Self::FindLSBSet((*this).words_[3]));
            }
        }
        -1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bitmap256 {
    pub words_: [usize; 4],
}

impl Bitmap256 {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { words_: rt::room!([usize; 4]) };
        Self::Clear(&raw mut this);
        this
    }

    /// Clears all of the bits.
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        rt::memset_inline(&raw mut (*this).words_ as *mut rt::c_void, 0i32, size_of::<[usize; 4]>());
    }

    /// Tests the bit with index c.
    #[inline]
    pub unsafe fn Test(this: *const Self, c: i32) -> bool {
        (*(&raw const (*this).words_ as *const usize).offset((c / 64) as isize) & 1usize.wrapping_shl((c % 64) as u32))
            != 0
    }

    /// Sets the bit with index c.
    #[inline]
    pub unsafe fn Set(this: *mut Self, c: i32) {
        *(&raw mut (*this).words_ as *mut usize).offset((c / 64) as isize) |= 1usize.wrapping_shl((c % 64) as u32);
    }

    /// Finds the least significant non-zero bit in n.
    #[inline]
    pub unsafe fn FindLSBSet(n: usize) -> i32 { rt::ctzll(n as u64) }
}
