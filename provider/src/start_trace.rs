// SPDX-License-Identifier: AGPL-3.0-only
// Diagnostic projection only. Layout: Calvados c17a6f3, connection_history.rs,
// device_information.rs, protocol.rs. The history clock unit is inferred.
fn le16(b: &[u8]) -> usize { u16::from_le_bytes([b[0],b[1]]) as usize }
fn clock(b: &[u8]) -> u64 { u64::from_le_bytes(b[..8].try_into().unwrap()) }

pub fn inspect(mut b: &[u8], local: Option<[u8;6]>, mut emit: impl FnMut(&str)) {
    while b.len() >= 4 {
        if b.starts_with(&[1,0,4,0]) {
            if b.len()<6 { emit("rx.ack.short"); return }
            emit(&format!("rx.ack.status.{:04x}",le16(&b[4..])));
            let Some(i)=b[6..].windows(4).position(|x|x==[4,0,4,0]) else{return};
            b=&b[6+i..]; continue;
        }
        if b.len()<6 || !b.starts_with(&[4,0,4,0]) { return }
        let op=le16(&b[4..]);
        match op {
            2|0x15|0x1d => emit(&format!("rx.settings.op.{op:04x}")),
            9 if b.len()>=11 && b[6]==6 && b[7]<=1 => emit(&format!("rx.ownership.{}",b[7])),
            9 if b.len()>=11 => emit(&format!("rx.control.id.{:02x}",b[6])),
            _=>{}
        }
        let size=match op {
            0x2b => {
                if b.len()<17 || b[6]!=1 {emit("history.bad_header");return}
                let n=le16(&b[7..]);
                if n%17!=0 || b.len()<17+n {emit("history.bad_length");return}
                let now=clock(&b[9..]);
                emit(&format!("history.now_us.{now}.count.{}",n/17));
                let mut others: Vec<[u8;6]>=Vec::new();
                for row in b[17..17+n].chunks_exact(17) {
                    let mut addr: [u8;6]=row[8..14].try_into().unwrap();
                    addr.reverse();
                    let who=if Some(addr)==local {"local".to_owned()} else {
                        let id=others.iter().position(|a|a==&addr).unwrap_or_else(||{others.push(addr);others.len()-1});
                        format!("other{id}")
                    };
                    let kind=match row[14] {2=>"HostLeft",5=>"BudConnected",6=>"BudLeft",9=>"PagedHost",10=>"HostConnected",11=>"Dropped",_=>"Unknown"};
                    emit(&format!("history.{who}.{kind}.kind.{:02x}.value.{:04x}.t_us.{}",row[14],le16(&row[15..]),clock(row)));
                }
                17+n
            }
            0x1d if b.len()>=11 && b[6]==2 => {
                let end=9+le16(&b[7..]);
                if !(11..=b.len()).contains(&end) {emit("firmware.bad_length");return}
                let mut fields=b[11..end].split_inclusive(|c| *c==0);
                if fields.nth(1)==Some(b"A3047\0".as_slice()) {
                    if let Some(v)=fields.nth(2).and_then(|s|s.strip_suffix(&[0])).and_then(|s|std::str::from_utf8(s).ok()) {
                        let parts:Vec<_>=v.split('.').collect();
                        let numeric=parts.len()==3 && parts.iter().all(|p|!p.is_empty() && p.bytes().all(|c|c.is_ascii_digit()));
                        let short=(3..=7).contains(&v.len()) && v.bytes().enumerate().all(|(i,c)|if i==1 {c.is_ascii_uppercase()} else {c.is_ascii_digit()});
                        if v.len()<=32 && (numeric || short) { emit(&format!("firmware.A3047.{v}")); }
                    }
                }
                end
            }
            0x2e if b.len()>=9 && b[8]<=2 => {
                let end=9+8*b[8] as usize;
                if b.len()<end{return}
                for s in b[9..end].chunks_exact(8) {
                    let role=if local.as_ref().is_some_and(|a|a[..]==s[..6]){"local"}else{"other"};
                    emit(&format!("snapshot.{role}.status.{:02x}.flags.{:02x}",s[6],s[7]));
                }
                end
            }
            0x0e if b.len()>=13 => {
                let role=if b[6..12]==[0;6]{"none"}else if local.is_some_and(|a|a.iter().rev().copied().eq(b[6..12].iter().copied())){"local"}else{"other"};
                emit(&format!("snapshot.source.{role}.mask.{:02x}",b[12]));13
            }
            4 if b.len()>=7=>7+5*b[6] as usize,
            6|0x19=>8,8|0x37|0x4b=>10,9=>11,0x15|0x40=>12,0xc|0x4e=>14,
            _=>return,
        };
        if size>b.len(){return}
        b=&b[size..];
    }
}
