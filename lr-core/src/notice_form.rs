// LetRecovery © 2026-present LetRecovery Team (Cloud-PE Dev.)。许可证：Apache 2.0 加附加条款，见 LICENSE。
//! 提交公告里填的内容（评分、投票、意见）时要用的工作量证明，和服务器 `/v1/notice` 的约定。
//!
//! 服务器每次出一道题，客户端要试上百万次才能算出来；答案和公告、电脑、内容绑在一起，改了哪一样都要重算。
//! 正常提交一次只要不到一秒，想刷几万条就要很久。
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const PROTOCOL: u32 = 1;
/// 服务器出的题再难也不会超过这么多；超过说明不对劲，不算了
const MAX_DIFFICULTY: u32 = 26;

#[derive(Clone, Debug, Deserialize)]
pub struct Challenge {
    pub challenge: String,
    pub difficulty: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Submission<'a> {
    pub protocol: u32,
    pub id: &'a str,
    pub challenge: &'a str,
    pub nonce: u64,
    pub device: &'a str,
    pub version: &'a str,
    pub language: &'a str,
    /// 填的内容，是一段 JSON 文字：原样算进答案里，不用担心两边写法不同
    pub data: &'a str,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// 这台电脑在这一条公告里的编号。每条公告都不同，对不上是同一台电脑；同一条公告里不变，所以只能算一次
pub fn device(machine: &str, id: &str) -> String {
    let sum = Sha256::digest(format!("letrecovery-notice-device\n{machine}\n{id}"));
    hex(&sum[..16])
}

fn zero_bits(sum: &[u8]) -> u32 {
    let mut bits = 0;
    for byte in sum {
        bits += byte.leading_zeros();
        if *byte != 0 {
            break;
        }
    }
    bits
}

/// 算出答案；题目不对劲时返回 None
pub fn solve<'a>(
    challenge: &'a Challenge,
    id: &'a str,
    device: &'a str,
    version: &'a str,
    language: &'a str,
    data: &'a str,
) -> Option<Submission<'a>> {
    if challenge.difficulty > MAX_DIFFICULTY {
        return None;
    }
    let sum = hex(&Sha256::digest(data.as_bytes()));
    // 前面这段不变，只算一次
    let mut prefix = Sha256::new();
    prefix.update(format!(
        "letrecovery-notice-v1\n{}\n{id}\n{device}\n{sum}\n",
        challenge.challenge
    ));
    let nonce = (0..1u64 << 32).find(|nonce| {
        let mut hasher = prefix.clone();
        hasher.update(nonce.to_string());
        zero_bits(&hasher.finalize()) >= challenge.difficulty
    })?;
    Some(Submission {
        protocol: PROTOCOL,
        id,
        challenge: &challenge.challenge,
        nonce,
        device,
        version,
        language,
        data,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 和服务器 `internal/notice` 的测试用同一组数
    #[test]
    fn the_server_agrees_with_the_answer() {
        let challenge = Challenge {
            challenge: format!("1798800000.12.0123456789abcdef.{}", "ab".repeat(16)),
            difficulty: 12,
        };
        let data = r#"{"rating":5,"text":"很好用"}"#;
        let device = "00112233445566778899aabbccddeeff";
        let answer = solve(
            &challenge,
            "2027-01-01-survey",
            device,
            "1.0.0.1",
            "zh-CN",
            data,
        );
        assert_eq!(answer.unwrap().nonce, 2581);
    }

    #[test]
    fn the_device_number_differs_between_announcements() {
        let one = device("guid", "a");
        assert_eq!(one.len(), 32);
        assert_eq!(one, device("guid", "a"));
        assert_ne!(one, device("guid", "b"));
        assert_ne!(one, device("other", "a"));
    }

    #[test]
    fn an_absurd_puzzle_is_refused() {
        let challenge = Challenge {
            challenge: "x".into(),
            difficulty: 60,
        };
        assert!(solve(&challenge, "a", "b", "1", "zh-CN", "{}").is_none());
    }
}
