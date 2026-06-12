# shredder-alloc

[![Crates.io](https://img.shields.io/crates/v/shredder-alloc.svg?style=for-the-badge&logo=rust)](https://crates.io/crates/shredder-alloc)
[![License](https://img.shields.io/crates/l/shredder-alloc.svg?style=for-the-badge)](LICENSE)

## What it does

It does what it says on the box, just
```rs
use shredder_alloc::init_shredder_alloc;

init_shredder_alloc!();
```
thats it, thats all, it's now doing the thing.

Alternatively if you wanna do some other dumb shit you can just grab the allocator struct:
```rs
use shredder_alloc::ShredderAlloc;
```
or you can use only the shredder function itself if you wanna do some shenanigans with that:
```rs
use shredder_alloc::shred;

unsafe {
    shred(ptr, len);
}
```
like so, and you will shred from wherever ptr is to ptr + len.

## License

[MPL-2.0](LICENSE)
