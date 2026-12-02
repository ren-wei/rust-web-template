import axios from 'axios';

export const axiosInstance = axios.create();

axiosInstance.interceptors.response.use(
  (response) => {
    // 文件下载（如 CSV 导出）不做统一解包，直接返回原始数据
    if (response.config.responseType === "blob" || response.config.responseType === "text") {
      return response.data;
    }
    const res = response.data as Res<any>;
    if (res.code === 200) {
      return res.data;
    } else {
      // 创建一个包含响应信息的错误对象，保留 response 以便后续拦截器处理
      const error = new Error(res.msg || 'Request failed') as any;
      error.response = {
        data: res,
        status: response.status,
      };
      throw error;
    }
  },
  (error) => {
    // 处理 HTTP 错误响应（如 400, 401, 403, 500 等）
    // 如果后端返回了错误消息，使用后端的消息
    if (error.response?.data?.msg) {
      error.message = error.response.data.msg;
    }
    return Promise.reject(error);
  }
);

// 导出原始 axios 实例，供外部添加拦截器
export default axiosInstance;

export function requestPost<T, R>(url: string, body?: T): Promise<R> {
  return axiosInstance.post(url, body);
}

export function requestGet<P, R>(url: string, params?: P): Promise<R> {
  return axiosInstance.get(url, { params });
}

export function requestPut<T, R>(url: string, body?: T): Promise<R> {
  return axiosInstance.put(url, body);
}

export function requestDelete<P, R>(url: string, params?: P): Promise<R> {
  return axiosInstance.delete(url, { params });
}

/**
 * 分页请求参数
 */
export interface PageRequest {
    /** 当前页码，默认1 */
    current: number;
    /** 每页大小，默认10 */
    size: number;
}

export interface Res<T> {
    code: number,
    data?: T,
    msg: string,
    success: boolean,
}
