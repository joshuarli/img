#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include "src/dec/webpi_dec.h"
#include "webp/decode.h"
#include "webp/encode.h"
#include "webp/mux.h"

typedef struct {
  const uint8_t* data;
  size_t size;
} ImgWebPChunk;

typedef int (*ImgWebPProgress)(int percent, void* user_data);

typedef struct {
  const uint8_t* samples;
  size_t samples_size;
  int width;
  int height;
  int stride;
  int channels;
  int lossless;
  float quality;
  int method;
  int lossless_level;
  int exact;
  int thread_level;
  int alpha_quality;
  ImgWebPProgress progress;
  void* progress_user_data;
  ImgWebPChunk icc;
  ImgWebPChunk exif;
  ImgWebPChunk xmp;
} ImgWebPEncodeRequest;

typedef struct {
  const uint8_t* input;
  size_t input_size;
  float quality;
  int method;
  int exact;
  int thread_level;
  int alpha_quality;
  ImgWebPProgress progress;
  void* progress_user_data;
  ImgWebPChunk icc;
  ImgWebPChunk exif;
  ImgWebPChunk xmp;
} ImgWebPSourceEncodeRequest;

typedef struct {
  uint8_t* bytes;
  size_t size;
} ImgWebPBuffer;

enum {
  IMG_WEBP_OK = 0,
  IMG_WEBP_INVALID_ARGUMENT = 1,
  IMG_WEBP_ABI_MISMATCH = 2,
  IMG_WEBP_INVALID_CONFIG = 3,
  IMG_WEBP_IMPORT_FAILED = 4,
  IMG_WEBP_ENCODE_FAILED = 5,
  IMG_WEBP_METADATA_FAILED = 6,
  IMG_WEBP_CANCELLED = 7
};

static int ProgressForward(int percent, const WebPPicture* picture) {
  const ImgWebPEncodeRequest* request = (const ImgWebPEncodeRequest*)picture->user_data;
  return request->progress == NULL || request->progress(percent, request->progress_user_data);
}

static int ChunkIsValid(ImgWebPChunk chunk) {
  return chunk.size == 0 || chunk.data != NULL;
}

static int HasMetadata(ImgWebPChunk icc, ImgWebPChunk exif, ImgWebPChunk xmp) {
  return icc.size != 0 || exif.size != 0 || xmp.size != 0;
}

static int SetChunk(WebPMux* mux, const char fourcc[4], ImgWebPChunk chunk) {
  WebPData data;
  if (chunk.size == 0) return 1;
  data.bytes = chunk.data;
  data.size = chunk.size;
  return WebPMuxSetChunk(mux, fourcc, &data, 1) == WEBP_MUX_OK;
}

static int CopyMetadata(ImgWebPChunk icc, ImgWebPChunk exif, ImgWebPChunk xmp, const uint8_t* encoded, size_t encoded_size, ImgWebPBuffer* output) {
  WebPData source_data;
  WebPData assembled;
  WebPMux* mux;
  int ok = 0;
  source_data.bytes = encoded;
  source_data.size = encoded_size;
  assembled.bytes = NULL;
  assembled.size = 0;
  mux = WebPMuxCreate(&source_data, 0);
  if (mux == NULL) return 0;
  if (SetChunk(mux, "ICCP", icc) &&
      SetChunk(mux, "EXIF", exif) &&
      SetChunk(mux, "XMP ", xmp) &&
      WebPMuxAssemble(mux, &assembled) == WEBP_MUX_OK &&
      assembled.bytes != NULL) {
    output->bytes = (uint8_t*)assembled.bytes;
    output->size = assembled.size;
    ok = 1;
  }
  WebPMuxDelete(mux);
  return ok;
}

int img_webp_encoder_version(void) {
  return WebPGetEncoderVersion();
}

void img_webp_buffer_free(ImgWebPBuffer* buffer) {
  if (buffer == NULL) return;
  WebPFree(buffer->bytes);
  buffer->bytes = NULL;
  buffer->size = 0;
}

int img_webp_encode(const ImgWebPEncodeRequest* request, ImgWebPBuffer* output) {
  WebPConfig config;
  WebPPicture picture;
  WebPMemoryWriter writer;
  size_t row_bytes;
  size_t needed;
  int status = IMG_WEBP_ENCODE_FAILED;
  int encoded_ok;

  if (request == NULL || output == NULL || request->samples == NULL ||
      request->width <= 0 || request->height <= 0 ||
      request->width > WEBP_MAX_DIMENSION || request->height > WEBP_MAX_DIMENSION ||
      (request->channels != 3 && request->channels != 4) ||
      request->stride < request->width * request->channels ||
      !ChunkIsValid(request->icc) || !ChunkIsValid(request->exif) || !ChunkIsValid(request->xmp)) {
    return IMG_WEBP_INVALID_ARGUMENT;
  }
  output->bytes = NULL;
  output->size = 0;
  row_bytes = (size_t)request->width * (size_t)request->channels;
  needed = (size_t)(request->height - 1) * (size_t)request->stride + row_bytes;
  if (needed > request->samples_size) return IMG_WEBP_INVALID_ARGUMENT;

  if (!WebPConfigInit(&config) || !WebPPictureInit(&picture)) return IMG_WEBP_ABI_MISMATCH;
  if (request->lossless) {
    if (request->lossless_level < 0 || request->lossless_level > 9 ||
        !WebPConfigLosslessPreset(&config, request->lossless_level)) {
      return IMG_WEBP_INVALID_CONFIG;
    }
  } else {
    config.quality = request->quality;
    config.method = request->method;
    config.alpha_quality = request->alpha_quality;
  }
  config.exact = request->exact != 0;
  config.thread_level = request->thread_level != 0;
  if (!WebPValidateConfig(&config)) return IMG_WEBP_INVALID_CONFIG;

  WebPMemoryWriterInit(&writer);
  picture.width = request->width;
  picture.height = request->height;
  picture.use_argb = config.lossless;
  picture.writer = WebPMemoryWrite;
  picture.custom_ptr = &writer;
  picture.progress_hook = ProgressForward;
  picture.user_data = (void*)request;

  if (!(request->channels == 4
        ? WebPPictureImportRGBA(&picture, request->samples, request->stride)
        : WebPPictureImportRGB(&picture, request->samples, request->stride))) {
    status = IMG_WEBP_IMPORT_FAILED;
    goto cleanup;
  }
  encoded_ok = WebPEncode(&config, &picture);
  if (!encoded_ok) {
    status = picture.error_code == VP8_ENC_ERROR_USER_ABORT
        ? IMG_WEBP_CANCELLED : IMG_WEBP_ENCODE_FAILED;
    goto cleanup;
  }
  if (writer.mem == NULL) goto cleanup;
  if (HasMetadata(request->icc, request->exif, request->xmp)) {
    if (CopyMetadata(request->icc, request->exif, request->xmp, writer.mem, writer.size, output)) {
      status = IMG_WEBP_OK;
    } else {
      status = IMG_WEBP_METADATA_FAILED;
    }
  } else {
    output->bytes = writer.mem;
    output->size = writer.size;
    writer.mem = NULL;
    writer.size = 0;
    status = IMG_WEBP_OK;
  }

cleanup:
  WebPPictureFree(&picture);
  WebPMemoryWriterClear(&writer);
  return status;
}

static int SourceProgressForward(int percent, const WebPPicture* picture) {
  const ImgWebPSourceEncodeRequest* request = (const ImgWebPSourceEncodeRequest*)picture->user_data;
  return request->progress == NULL || request->progress(percent, request->progress_user_data);
}

int img_webp_decode_frame(const uint8_t* input, size_t input_size, uint8_t* output,
                          size_t output_size, int width, int height, int format,
                          int alpha) {
  WebPDecoderConfig config;
  VP8StatusCode status;
  if (!WebPInitDecoderConfig(&config)) return VP8_STATUS_INVALID_PARAM;
  status = WebPGetFeatures(input, input_size, &config.input);
  if (status != VP8_STATUS_OK) return status;
  if (config.input.format != format || config.input.has_animation ||
      config.input.width != width || config.input.height != height ||
      config.input.has_alpha != alpha) {
    return VP8_STATUS_INVALID_PARAM;
  }
  config.options.use_threads = 1;
  config.output.is_external_memory = 1;
  config.output.colorspace = alpha ? MODE_RGBA : MODE_RGB;
  config.output.u.RGBA.rgba = output;
  config.output.u.RGBA.stride = width * (alpha ? 4 : 3);
  config.output.u.RGBA.size = output_size;
  status = WebPDecode(input, input_size, &config);
  WebPFreeDecBuffer(&config.output);
  return status;
}

static int ImportWebPPictureYUV(const uint8_t* input, size_t input_size, WebPPicture* picture) {
  WebPDecoderConfig decoder;
  WebPHeaderStructure headers = {0};
  const uint8_t* frame;
  size_t frame_size;
  int width;
  int height;
  int alpha;
  size_t uv_size;
  VP8StatusCode decode_status;

  if (!WebPInitDecoderConfig(&decoder)) return IMG_WEBP_ABI_MISMATCH;
  if (WebPGetFeatures(input, input_size, &decoder.input) != VP8_STATUS_OK ||
      decoder.input.has_animation) {
    return IMG_WEBP_INVALID_ARGUMENT;
  }
  headers.data = input;
  headers.data_size = input_size;
  headers.have_all_data = 1;
  if (WebPParseHeaders(&headers) != VP8_STATUS_OK) return IMG_WEBP_INVALID_ARGUMENT;
  frame = input + headers.offset;
  frame_size = headers.compressed_size;
  if (headers.is_lossless && headers.offset >= 8 &&
      memcmp(frame - 8, "VP8L", 4) == 0) {
    // Keep the chunk header: a valid VP8L payload can be shorter than 12 bytes.
    frame -= 8;
    frame_size += 8;
  } else if (!headers.is_lossless && headers.alpha_data != NULL) {
    // libwebp accepts the internal ALPH + VP8 chunk sequence without RIFF.
    const uint8_t* alpha_chunk = headers.alpha_data - 8;
    frame_size += (size_t)(frame - alpha_chunk);
    frame = alpha_chunk;
  }
  width = decoder.input.width;
  height = decoder.input.height;
  if (width <= 0 || height <= 0 || width > WEBP_MAX_DIMENSION || height > WEBP_MAX_DIMENSION) {
    return IMG_WEBP_INVALID_ARGUMENT;
  }
  alpha = decoder.input.has_alpha != 0;
  picture->width = width;
  picture->height = height;
  picture->use_argb = 0;
  picture->colorspace = alpha ? WEBP_YUV420A : WEBP_YUV420;
  if (!WebPPictureAlloc(picture)) return IMG_WEBP_IMPORT_FAILED;

  decoder.output.is_external_memory = 1;
  decoder.output.colorspace = alpha ? MODE_YUVA : MODE_YUV;
  uv_size = (size_t)((height + 1) / 2) * (size_t)picture->uv_stride;
  decoder.output.u.YUVA.y = picture->y;
  decoder.output.u.YUVA.u = picture->u;
  decoder.output.u.YUVA.v = picture->v;
  decoder.output.u.YUVA.a = picture->a;
  decoder.output.u.YUVA.y_stride = picture->y_stride;
  decoder.output.u.YUVA.u_stride = picture->uv_stride;
  decoder.output.u.YUVA.v_stride = picture->uv_stride;
  decoder.output.u.YUVA.a_stride = picture->a_stride;
  decoder.output.u.YUVA.y_size = (size_t)height * (size_t)picture->y_stride;
  decoder.output.u.YUVA.u_size = uv_size;
  decoder.output.u.YUVA.v_size = uv_size;
  decoder.output.u.YUVA.a_size = (size_t)height * (size_t)picture->a_stride;

  decode_status = WebPDecode(frame, frame_size, &decoder);
  WebPFreeDecBuffer(&decoder.output);
  return decode_status == VP8_STATUS_OK ? IMG_WEBP_OK : IMG_WEBP_IMPORT_FAILED;
}

int img_webp_encode_webp_lossy(const ImgWebPSourceEncodeRequest* request, ImgWebPBuffer* output) {
  WebPConfig config;
  WebPPicture picture;
  WebPMemoryWriter writer;
  int status = IMG_WEBP_ENCODE_FAILED;
  int encoded_ok;

  if (request == NULL || output == NULL || request->input == NULL || request->input_size == 0 ||
      !ChunkIsValid(request->icc) || !ChunkIsValid(request->exif) || !ChunkIsValid(request->xmp)) {
    return IMG_WEBP_INVALID_ARGUMENT;
  }
  output->bytes = NULL;
  output->size = 0;
  if (!WebPConfigInit(&config) || !WebPPictureInit(&picture)) return IMG_WEBP_ABI_MISMATCH;
  config.quality = request->quality;
  config.method = request->method;
  config.alpha_quality = request->alpha_quality;
  config.exact = request->exact != 0;
  config.thread_level = request->thread_level != 0;
  if (!WebPValidateConfig(&config)) return IMG_WEBP_INVALID_CONFIG;

  WebPMemoryWriterInit(&writer);
  picture.writer = WebPMemoryWrite;
  picture.custom_ptr = &writer;
  picture.progress_hook = SourceProgressForward;
  picture.user_data = (void*)request;
  status = ImportWebPPictureYUV(request->input, request->input_size, &picture);
  if (status != IMG_WEBP_OK) goto cleanup;

  encoded_ok = WebPEncode(&config, &picture);
  if (!encoded_ok) {
    status = picture.error_code == VP8_ENC_ERROR_USER_ABORT
        ? IMG_WEBP_CANCELLED : IMG_WEBP_ENCODE_FAILED;
    goto cleanup;
  }
  if (writer.mem == NULL) {
    status = IMG_WEBP_ENCODE_FAILED;
    goto cleanup;
  }
  if (HasMetadata(request->icc, request->exif, request->xmp)) {
    status = CopyMetadata(request->icc, request->exif, request->xmp, writer.mem, writer.size, output)
        ? IMG_WEBP_OK : IMG_WEBP_METADATA_FAILED;
  } else {
    output->bytes = writer.mem;
    output->size = writer.size;
    writer.mem = NULL;
    writer.size = 0;
    status = IMG_WEBP_OK;
  }

cleanup:
  WebPPictureFree(&picture);
  WebPMemoryWriterClear(&writer);
  return status;
}
