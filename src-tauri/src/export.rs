use std::io::Cursor;

use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

pub struct Decoded {
    pub channels: Vec<Vec<f32>>,
    pub sample_rate: u32,
}

pub fn decode_mp3(mp3: Vec<u8>) -> Result<Decoded, String> {
    let source = MediaSourceStream::new(Box::new(Cursor::new(mp3)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mp3");
    let mut format = symphonia::default::get_probe()
        .probe(&hint, source, FormatOptions::default(), MetadataOptions::default())
        .map_err(|e| format!("Unreadable MP3: {e}"))?;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or("MP3 has no audio track")?;
    let track_id = track.id;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or("MP3 has no audio parameters")?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .map_err(|e| format!("No MP3 decoder: {e}"))?;

    let mut channels: Vec<Vec<f32>> = Vec::new();
    let mut sample_rate = 0;
    let mut interleaved: Vec<f32> = Vec::new();

    while let Some(packet) = format.next_packet().map_err(|e| e.to_string())? {
        if packet.track_id != track_id {
            continue;
        }
        let buffer = match decoder.decode(&packet) {
            Ok(buffer) => buffer,
            Err(Error::DecodeError(_)) => continue,
            Err(e) => return Err(e.to_string()),
        };
        let count = buffer.spec().channels().count();
        sample_rate = buffer.spec().rate();
        if channels.is_empty() {
            channels = vec![Vec::new(); count];
        }
        interleaved.resize(buffer.samples_interleaved(), 0.0);
        buffer.copy_to_slice_interleaved(&mut interleaved);
        for frame in interleaved.chunks_exact(count) {
            for (channel, sample) in channels.iter_mut().zip(frame) {
                channel.push(*sample);
            }
        }
    }

    if channels.is_empty() {
        return Err("MP3 contains no audio".into());
    }
    Ok(Decoded {
        channels,
        sample_rate,
    })
}

pub fn encode_wav(channels: &[Vec<f32>], sample_rate: u32) -> Result<Vec<u8>, String> {
    let spec = hound::WavSpec {
        channels: channels.len() as u16,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut out = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(&mut out, spec).map_err(|e| e.to_string())?;
    let length = channels.iter().map(Vec::len).min().unwrap_or(0);
    for i in 0..length {
        for channel in channels {
            let sample = (channel[i].clamp(-1.0, 1.0) * 32767.0).round() as i16;
            writer.write_sample(sample).map_err(|e| e.to_string())?;
        }
    }
    writer.finalize().map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

// LAME's encoder delay (576) plus the MP3 decoder delay (529). Splice's previews carry no
// LAME header, so nothing removes it; measured against the attacks of 112 drum one-shots.
const MP3_DELAY: usize = 576 + 529;

fn exact_length_ms(duration_ms: f64, bpm: Option<f64>) -> Option<f64> {
    let beat_ms = 60_000.0 / bpm.filter(|b| *b > 0.0)?;
    let exact_ms = (duration_ms / beat_ms).round() * beat_ms;
    (0.0..1.0)
        .contains(&(exact_ms - duration_ms))
        .then_some(exact_ms)
}

pub fn trim(decoded: &mut Decoded, duration_ms: f64, bpm: Option<f64>, cut_delay: bool) {
    let rate = decoded.sample_rate as f64;
    let start = if cut_delay { MP3_DELAY } else { 0 };
    let length = if duration_ms > 0.0 {
        let length_ms = exact_length_ms(duration_ms, bpm).unwrap_or(duration_ms + 1.0);
        let samples = (length_ms / 1000.0 * rate).ceil() as usize;
        Some(if cut_delay { samples } else { samples + MP3_DELAY })
    } else {
        None
    };
    for channel in &mut decoded.channels {
        channel.drain(..start.min(channel.len()));
        if let Some(length) = length {
            channel.truncate(length);
        }
    }
}

#[tauri::command]
pub async fn mp3_to_wav(request: tauri::ipc::Request<'_>) -> Result<tauri::ipc::Response, String> {
    let tauri::ipc::InvokeBody::Raw(mp3) = request.body() else {
        return Err("Expected raw MP3 bytes".into());
    };
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<f64>().ok())
    };
    let duration_ms = header("duration-ms").unwrap_or(0.0);
    let bpm = header("bpm");
    let cut_delay = header("cut-delay").unwrap_or(1.0) != 0.0;

    let mut decoded = decode_mp3(mp3.clone())?;
    trim(&mut decoded, duration_ms, bpm, cut_delay);
    Ok(tauri::ipc::Response::new(encode_wav(
        &decoded.channels,
        decoded.sample_rate,
    )?))
}
