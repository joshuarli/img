#include <stddef.h>
#include <stdint.h>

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

static int HasMetadata(const ImgWebPEncodeRequest* request) {
  return request->icc.size != 0 || request->exif.size != 0 || request->xmp.size != 0;
}

static int SetChunk(WebPMux* mux, const char fourcc[4], ImgWebPChunk chunk) {
  WebPData data;
  if (chunk.size == 0) return 1;
  data.bytes = chunk.data;
  data.size = chunk.size;
  return WebPMuxSetChunk(mux, fourcc, &data, 1) == WEBP_MUX_OK;
}

static int CopyMetadata(const ImgWebPEncodeRequest* request, const uint8_t* encoded, size_t encoded_size, ImgWebPBuffer* output) {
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
  if (SetChunk(mux, "ICCP", request->icc) &&
      SetChunk(mux, "EXIF", request->exif) &&
      SetChunk(mux, "XMP ", request->xmp) &&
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
  if (HasMetadata(request)) {
    if (CopyMetadata(request, writer.mem, writer.size, output)) {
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
