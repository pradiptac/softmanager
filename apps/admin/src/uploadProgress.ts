/** PUT a File with upload progress via XHR (fetch has no upload progress). */

export type UploadProgress = {
  loaded: number
  total: number
  percent: number
}

const STALL_MS = 90_000

export function putFileWithProgress(
  url: string,
  file: File,
  headers: Record<string, string>,
  onProgress: (p: UploadProgress) => void,
): Promise<Response> {
  return new Promise((resolve, reject) => {
    const xhr = new XMLHttpRequest()
    xhr.open('PUT', url)
    for (const [k, v] of Object.entries(headers)) {
      xhr.setRequestHeader(k, v)
    }

    let lastProgressAt = Date.now()
    const stallTimer = window.setInterval(() => {
      if (Date.now() - lastProgressAt > STALL_MS) {
        window.clearInterval(stallTimer)
        xhr.abort()
      }
    }, 5_000)

    const finish = () => window.clearInterval(stallTimer)

    xhr.upload.onprogress = (ev) => {
      lastProgressAt = Date.now()
      if (!ev.lengthComputable && file.size <= 0) return
      const total = ev.lengthComputable ? ev.total : file.size
      const loaded = ev.loaded
      const percent = total > 0 ? Math.min(100, Math.round((loaded / total) * 100)) : 0
      onProgress({ loaded, total, percent })
    }
    xhr.onload = () => {
      finish()
      lastProgressAt = Date.now()
      onProgress({ loaded: file.size, total: file.size, percent: 100 })
      resolve(
        new Response(xhr.responseText || null, {
          status: xhr.status,
          statusText: xhr.statusText,
        }),
      )
    }
    xhr.onerror = () => {
      finish()
      reject(
        new Error(
          'Network error during upload (often R2 CORS — allow this admin origin for PUT with Content-Type)',
        ),
      )
    }
    xhr.onabort = () => {
      finish()
      reject(new Error('Upload stalled or aborted — check network / R2 CORS and retry'))
    }
    xhr.send(file)
  })
}

export function formatBytes(n: number): string {
  if (!Number.isFinite(n) || n < 0) return '—'
  if (n < 1024) return `${n} B`
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`
  if (n < 1024 * 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} MB`
  return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`
}
