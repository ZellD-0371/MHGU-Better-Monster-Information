//! Validate the menu translator without rejecting an existing Forge hook.
pub fn menu_entry(words:[u32;4],site:u32)->bool{
 const ORIGINAL:[u32;4]=[0xe3a02010,0xe3a00040,0xe0022821,0xe0000821];
 if words==ORIGINAL{return true}
 chained(words,ORIGINAL,site)
}

/// Another mod's Forge hook over an original entry: `ldr pc,[pc,#-4]`, an aligned non-zero target other
/// than the site, and the untouched original tail. No upper bound: Recomp 0.21.1 loads large plugins
/// (KatSmithy) at 0xF0100000.
pub fn chained(words:[u32;4],original:[u32;4],site:u32)->bool{
 words[0]==0xe51ff004&&words[1]>=0x10000&&words[1]&3==0&&words[1]!=site&&words[2..]==original[2..]
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn intact_and_chained_menu_entries(){
  let original=[0xe3a02010,0xe3a00040,0xe0022821,0xe0000821];
  assert!(menu_entry(original,0x5de4f8));
  let hooked=[0xe51ff004,0x03951000,original[2],original[3]];
  assert!(menu_entry(hooked,0x5de4f8));
  // KatSmithy in Recomp's second plugin region
  assert!(menu_entry([0xe51ff004,0xf011c26c,original[2],original[3]],0x5de4f8));
  // Sound entry chained by a plugin in the second region
  let sound=[0xe1a02000,0xe59200c0,0xe3500000,0x012fff1e];
  assert!(chained([0xe51ff004,0xf011c26c,sound[2],sound[3]],sound,0x6eeb78));
  assert!(!chained([0xe51ff004,0x6eeb78,sound[2],sound[3]],sound,0x6eeb78));
  for (index,value) in [(0,0xea000000),(1,0),(1,0x03951001),(1,0x5de4f8),(2,0),(3,0)]{
   let mut invalid=hooked;invalid[index]=value;assert!(!menu_entry(invalid,0x5de4f8));
  }
 }
}
