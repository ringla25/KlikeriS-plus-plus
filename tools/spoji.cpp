// Verno uvecanje lica: spaja susedne kadrove (opticki tok) u 4x mrezu i mesa sa AI slikom.
// AI sluzi za odelo, ivice i pozadinu; na kozi dominira stvarni snimak, da se lice ne "izmislja".
// upotreba: spoji IN_DIR AI_DIR BROJ SIRINA VISINA UDEO_AI_NA_KOZI ZRNO IZLAZ.yuv
#include <opencv2/opencv.hpp>
#include <opencv2/video/tracking.hpp>
#include <cstdio>
#include <vector>
using namespace cv;
static std::string put(const char* d, int i, const char* e = "png") { char b[4096]; snprintf(b, sizeof b, "%s/%05d.%s", d, i + 1, e); return b; }
int main(int c, char** a) {
    const int n = atoi(a[3]), W = atoi(a[4]), H = atoi(a[5]);
    const float udeo = atof(a[6]), zrno = atof(a[7]);
    std::vector<Mat> ul(n), g2(n);
    for (int i = 0; i < n; i++) ul[i] = imread(put(a[1], i));
    const Size m = ul[0].size(), v = m * 4;
    parallel_for_(Range(0, n), [&](const Range& r) {
        for (int i = r.start; i < r.end; i++) {
            Mat g; cvtColor(ul[i], g, COLOR_BGR2GRAY); resize(g, g2[i], m * 3, 0, 0, INTER_CUBIC);
        }
    });
    Mat mx(v, CV_32F), my(v, CV_32F);
    for (int y = 0; y < v.height; y++) for (int x = 0; x < v.width; x++) { mx.at<float>(y, x) = (x + .5f) / 4 - .5f; my.at<float>(y, x) = (y + .5f) / 4 - .5f; }
    auto osnova = [&](int i, Ptr<DISOpticalFlow> dis) {
        Mat ref; { Mat f; ul[i].convertTo(f, CV_32FC3); resize(f, ref, v, 0, 0, INTER_LANCZOS4); }
        Mat refg; cvtColor(ref, refg, COLOR_BGR2GRAY); GaussianBlur(refg, refg, {}, 2.0);
        Mat zb = ref.clone(), te(v, CV_32F, Scalar(1));
        for (int d = -3; d <= 3; d++) {
            int j = i + d; if (!d || j < 0 || j >= n) continue;
            Mat tok; dis->calc(g2[i], g2[j], tok);
            Mat t4, ch[2]; resize(tok, t4, v, 0, 0, INTER_LINEAR); split(t4, ch);
            Mat f, w; ul[j].convertTo(f, CV_32FC3); remap(f, w, mx + ch[0] / 3, my + ch[1] / 3, INTER_LANCZOS4, BORDER_REPLICATE);
            Mat wg; cvtColor(w, wg, COLOR_BGR2GRAY); GaussianBlur(wg, wg, {}, 2.0);
            Mat e = (wg - refg); Mat t; exp(-(e.mul(e)) / (2 * 4.0 * 4.0), t); t *= 1.0 / (1 + .35 * abs(d)); // pogresan tok -> tezina ~0
            Mat t3; merge(std::vector<Mat>{t, t, t}, t3); zb += w.mul(t3); te += t;
        }
        Mat t3; merge(std::vector<Mat>{te, te, te}, t3); Mat o = zb / t3;
        Mat f; ul[i].convertTo(f, CV_32FC3);                      // umanjena mora da lici na original
        for (int k = 0; k < 2; k++) { Mat l; resize(o, l, m, 0, 0, INTER_AREA); Mat r = f - l, R; GaussianBlur(r, r, {}, .7); resize(r, R, v, 0, 0, INTER_CUBIC); o += R * .7; }
        Mat b1, b2; GaussianBlur(o, b1, {}, 1.6); GaussianBlur(o, b2, {}, 4.0);
        return Mat(o + (o - b1) * .55 + (o - b2) * .15);
    };
    std::vector<Mat> izl(n);
    parallel_for_(Range(0, n), [&](const Range& r) {
        auto dis = DISOpticalFlow::create(DISOpticalFlow::PRESET_MEDIUM);
        for (int i = r.start; i < r.end; i++) {
            Mat b = osnova(i, dis), ai = imread(put(a[2], i)); ai.convertTo(ai, CV_32FC3);
            Mat f; ul[i].convertTo(f, CV_32FC3);                  // boja i svetlost AI slike nazad na original
            { Mat l; resize(ai, l, m, 0, 0, INTER_AREA); Mat d = f - l, D; GaussianBlur(d, d, {}, 1.2); resize(d, D, v, 0, 0, INTER_CUBIC); ai += D; }
            Mat u8, yc; ul[i].copyTo(u8); GaussianBlur(u8, u8, {}, .8); cvtColor(u8, yc, COLOR_BGR2YCrCb);
            Mat k; inRange(yc, Scalar(55, 137, 100), Scalar(245, 175, 126), k);
            morphologyEx(k, k, MORPH_OPEN, Mat::ones(2, 2, CV_8U));
            morphologyEx(k, k, MORPH_CLOSE, getStructuringElement(MORPH_ELLIPSE, {13, 13}));  // oci, usta, obrve
            dilate(k, k, getStructuringElement(MORPH_ELLIPSE, {3, 3}));
            Mat K; k.convertTo(K, CV_32F, 1 / 255.); GaussianBlur(K, K, {}, 1.3); resize(K, K, v, 0, 0, INTER_CUBIC);
            K = max(0, min(1, K)); Mat wa = 1 - K * (1 - udeo); wa *= .85;                     // i van koze malo stvarne slike
            Mat w3; merge(std::vector<Mat>{wa, wa, wa}, w3);
            izl[i] = ai.mul(w3) + b.mul(Scalar::all(1) - w3); izl[i].convertTo(izl[i], CV_8UC3);
            Mat o; resize(izl[i], o, {W, H}, 0, 0, INTER_AREA); izl[i] = o;                    // samo konacna velicina ostaje u memoriji
        }
    });
    FILE* o_f = fopen(a[8], "wb"); if (!o_f) return 1;
    RNG rng(7);
    for (int i = 0; i < n; i++) {
        Mat o = izl[i];
        if (zrno > 0) { Mat z(H, W, CV_32F); rng.fill(z, RNG::NORMAL, 0, zrno); Mat f; o.convertTo(f, CV_32FC3); Mat z3; merge(std::vector<Mat>{z, z, z}, z3); f += z3; f.convertTo(o, CV_8UC3); }
        Mat y; cvtColor(o, y, COLOR_BGR2YUV_I420);
        // OpenCV I420 je BT.601 ogranicen opseg, isto sto i igra ocekuje
        fwrite(y.data, 1, y.total(), o_f);
    }
    return fclose(o_f) ? 1 : 0;
}
